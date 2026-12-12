use std::{collections::HashMap, sync::Arc};

use anyhow::Context;
use distributed_topic_tracker::GossipSender;
use iroh::{Endpoint, EndpointAddr, EndpointId};
use parking_lot::{MappedRwLockWriteGuard, Mutex, RwLock, RwLockWriteGuard};
use pocket_relay_desktop_local_socket_tunnel::SocketTunnelPool;
use pocket_relay_desktop_services::{
    models::{game_manager::GameSettings, game_rules::RuleSet, users::MinimalUserDto},
    services::game_manager::{
        AddUserSubscriptionEvent, GameManagerEvent, GameSetupEventContext, PlayerJoiningEvent,
        UserSubscriptionData, UserSubscriptionUpdateEvent,
    },
};
use tokio::sync::{mpsc, oneshot};
use tokio_util::codec::{FramedRead, FramedWrite};

use crate::{
    game::{
        GameIneligibleReason, HostIrohGame, IrohGame, IrohGameActorAcceptOutcome,
        IrohGameActorAccepted, IrohGamePlayer, IrohGamePlayerSnapshot, IrohGameState,
        PlayerIrohGame,
    },
    game_protocol::{self, GameProtocolActor, request_response},
    game_protocol_actor::{GameProtocolActorWriteRef, create_game_protocol_actor_writer},
    game_protocol_codec::{GameProtocolCodec, GameProtocolMessage, GameProtocolMessageJoin},
    gossip::{AnnounceGameMessage, AnnounceMatchmakingMessage, GossipMessage},
};

#[derive(Debug)]
pub struct IrohGameManagerState {
    endpoint: Endpoint,
    pub game: RwLock<Option<IrohGame>>,
    /// Must be an async mutex as its held across the broadcast await
    gossip_tx: tokio::sync::Mutex<GossipSender>,
    matchmaking: Mutex<Option<MatchmakingState>>,
    pub pool: Arc<SocketTunnelPool>,
}

impl IrohGameManagerState {
    pub fn new(endpoint: Endpoint, gossip_tx: GossipSender, pool: Arc<SocketTunnelPool>) -> Self {
        Self {
            endpoint,
            game: RwLock::new(None),
            gossip_tx: tokio::sync::Mutex::new(gossip_tx),
            matchmaking: Mutex::new(None),
            pool,
        }
    }
}

#[derive(Debug)]
struct MatchmakingState {
    /// The rule set the user is searching for
    target_rules: RuleSet,
    /// Channel to notify the matchmaker when a matching game is found
    notifier: Option<oneshot::Sender<AnnounceGameMessage>>,
}

impl IrohGameManagerState {
    /// Announce to the gossip network that we are matchmaking for the provided rule set
    pub async fn announce_matchmaking(&self, rules: Vec<(String, String)>) -> anyhow::Result<()> {
        let message = GossipMessage::AnnounceMatchmaking(AnnounceMatchmakingMessage { rules });
        let message = serde_json::to_vec(&message)?;

        let gossip_tx = &mut *self.gossip_tx.lock().await;
        gossip_tx.broadcast(message.into()).await?;

        Ok(())
    }

    /// Announce to the gossip network the current state of our match
    pub async fn announce_match(
        &self,
        host: EndpointAddr,
        state: IrohGameState,
    ) -> anyhow::Result<()> {
        let message = GossipMessage::AnnounceGame(AnnounceGameMessage {
            host,
            state: state.state,
            attributes: state.attributes,
            setting: state.setting,
        });
        let message = serde_json::to_vec(&message)?;
        let gossip_tx = &mut *self.gossip_tx.lock().await;
        gossip_tx.broadcast(message.into()).await?;
        Ok(())
    }

    /// Attempts to complete matchmaking using a game that was discovered through gossip
    pub async fn try_complete_matchmaking(
        &self,
        message: AnnounceGameMessage,
    ) -> anyhow::Result<()> {
        let matchmaking = &mut *self.matchmaking.lock();
        let matchmaking_state: &mut MatchmakingState = match matchmaking.as_mut() {
            Some(value) => value,

            // We aren't looking for a match
            None => return Ok(()),
        };

        let matches = matchmaking_state.target_rules.matches(&message.attributes);
        if !matches {
            return Ok(());
        }

        let notifier = match matchmaking_state.notifier.take() {
            Some(value) => value,
            // Someone already stole this notifier, this state is invalid
            None => return Ok(()),
        };

        _ = notifier.send(message);
        *matchmaking = None;
        Ok(())
    }

    /// Checks the current match against the matchmaking request to see if
    /// we should announce our match for the user
    pub async fn try_response_matchmaking_announce(
        &self,
        message: AnnounceMatchmakingMessage,
    ) -> anyhow::Result<()> {
        let (host_addr, state) = {
            let game = &*self.game.read();
            let game = match game.as_ref() {
                Some(value) => value,
                // Not in a game
                None => return Ok(()),
            };

            let game = match game {
                IrohGame::Host(game) => game,
                _ => anyhow::bail!("non host game cannot answer matchmaking announcements"),
            };

            if game.check_joinable().is_err() {
                return Ok(());
            }

            (game.host_addr.clone(), game.state.clone())
        };

        let game_rules = RuleSet::new(message.rules);
        let matches = game_rules.matches(&state.attributes);
        if matches {
            self.announce_match(host_addr, state).await?;
        }

        Ok(())
    }

    /// Enters the matchmaking state with the provided rules and announces them
    pub async fn begin_matchmaking(
        &self,
        rules: Vec<(String, String)>,
        tx: oneshot::Sender<AnnounceGameMessage>,
    ) -> anyhow::Result<()> {
        // Initialize our rule set and return channel
        {
            let rules: RuleSet = RuleSet::new(rules.clone());
            let value = &mut *self.matchmaking.lock();
            *value = Some(MatchmakingState {
                target_rules: rules,
                notifier: Some(tx),
            });
        }

        // Announce to the network we are matchmaking
        self.announce_matchmaking(rules).await?;
        Ok(())
    }

    /// Clears the matchmaking state to stop accepting matches
    pub fn cancel_matchmaking(&self) {
        let value = &mut *self.matchmaking.lock();
        *value = None;
    }

    /// Sets the active [IrohGame] instance returning the guarded value
    pub fn set_game(&self, game: IrohGame) -> MappedRwLockWriteGuard<'_, IrohGame> {
        let value = self.game.write();
        RwLockWriteGuard::map(value, |guard| guard.insert(game))
    }

    /// Forwards a game manager message received over the network through the
    /// game event channel
    pub fn forward_game_manager_event(&self, game_event: GameManagerEvent) -> anyhow::Result<()> {
        let game = &*self.game.read();
        let game = match game {
            Some(game) => game,
            None => anyhow::bail!("no active game"),
        };

        game.emit_event_to_self(game_event)
            .context("event channel closed")?;

        Ok(())
    }

    /// Attempts to accept an actor into the game (Host only)
    pub fn try_accept_actor(
        &self,
        addr: EndpointId,
        actor: GameProtocolActorWriteRef,
        user: MinimalUserDto,
    ) -> anyhow::Result<IrohGameActorAcceptOutcome> {
        let game = &mut *self.game.write();
        let game = match game.as_mut() {
            Some(value) => value,
            None => {
                return Ok(IrohGameActorAcceptOutcome::Ineligible(
                    GameIneligibleReason::NoGame,
                ));
            }
        };
        let game = match game {
            IrohGame::Host(game) => game,
            _ => {
                return Ok(IrohGameActorAcceptOutcome::Ineligible(
                    GameIneligibleReason::NotHost,
                ));
            }
        };

        if let Err(error) = game.check_joinable() {
            return Ok(IrohGameActorAcceptOutcome::Ineligible(error));
        }

        // Notify all existing players of the new player who has no game
        game.emit_game_event(GameManagerEvent::AddUserSubscription(
            AddUserSubscriptionEvent {
                data: UserSubscriptionData { game: None },
                user: user.clone(),
            },
        ))
        .context("failed to notify user subscription")?;

        let index = game.players.len();
        let slot = index + 1;

        // Notify other players of the joining
        game.emit_game_event(GameManagerEvent::PlayerJoining(PlayerJoiningEvent {
            user: user.clone(),
            slot,
        }))
        .context("failed to notify player joining")?;

        game.players.push(IrohGamePlayer {
            addr,
            actor: Some(actor),
            user: user.clone(),
        });

        let added_player = game
            .players
            .get(index)
            .context("freshly inserted player doesn't exist")?;

        // Notify the game setup event to the added player
        added_player
            .emit_game_event(GameManagerEvent::GameSetup(
                game.create_setup_event(GameSetupEventContext::Matchmaking),
            ))
            .context("failed to send game setup")?;

        // The update is sent to everyone including the player themselves because
        // they are subscribed to themselves as part of the login process
        game.emit_game_event(GameManagerEvent::UserSubscriptionUpdate(
            UserSubscriptionUpdateEvent {
                data: UserSubscriptionData { game: Some(1) },
                user,
            },
        ))
        .context("failed to send subscription update")?;

        // - Send add user subs to subscribe all existing players to the new player (Done)
        // - Notify all other players of join (Done)
        // - Send game setup message (Done)

        let state = game.state.clone();
        let players = game
            .players
            .iter()
            .map(|player| IrohGamePlayerSnapshot {
                addr: player.addr,
                user: player.user.clone(),
            })
            .collect();

        Ok(IrohGameActorAcceptOutcome::Accepted(
            IrohGameActorAccepted {
                index,
                state,
                players,
            },
        ))
    }

    /// Attempts to establish a joined slot in a game to construct a game instance
    ///
    pub async fn try_establish_game_client(
        self: &Arc<Self>,
        user: MinimalUserDto,
        event_tx: mpsc::UnboundedSender<GameManagerEvent>,
        game_message: AnnounceGameMessage,
    ) -> anyhow::Result<IrohGame> {
        let host_connection = self
            .endpoint
            .connect(game_message.host.clone(), game_protocol::ALPN)
            .await?;

        let (write, read) = host_connection
            .accept_bi()
            .await
            .context("failed to accept host bi directional connection")?;

        let mut read = FramedRead::new(read, GameProtocolCodec);
        let mut write = FramedWrite::new(write, GameProtocolCodec);

        let response = request_response(
            &mut read,
            &mut write,
            GameProtocolMessage::Join(GameProtocolMessageJoin { user: user.clone() }),
        )
        .await
        .context("failed to complete join")?;

        let game_joined = match response {
            GameProtocolMessage::Joined(value) => value,
            GameProtocolMessage::JoinFailed(msg) => {
                anyhow::bail!("failed to join: {}", msg.reason);
            }
            _ => anyhow::bail!("unexpected message"),
        };

        // Transfer the host connection to an actor
        let msg_tx = create_game_protocol_actor_writer(write);
        let host_actor = GameProtocolActor::new(
            host_connection,
            read,
            msg_tx,
            self.clone(),
            // Player is index 0 because they are the host actor
            Some(0),
        );
        let host_msg_tx = host_actor.msg_tx.clone();
        host_actor.start();

        let players = game_joined
            .players
            .into_iter()
            .map(|player| IrohGamePlayerSnapshot {
                addr: player.addr,
                user: player.user,
            })
            .collect();

        let game = PlayerIrohGame {
            event_tx,
            current_slot: game_joined.index,
            host_addr: game_message.host,
            host_actor: host_msg_tx,
            players,
        };

        Ok(IrohGame::Player(game))
    }

    /// Attempts to complete a matchmaking connection from the perspective of the client
    pub async fn try_complete_matchmaking_client(
        self: &Arc<Self>,
        user: MinimalUserDto,
        event_tx: mpsc::UnboundedSender<GameManagerEvent>,
        rx: oneshot::Receiver<AnnounceGameMessage>,
    ) -> anyhow::Result<()> {
        let message = match rx.await {
            Ok(value) => value,

            // Matchmaking was cancelled since the sender was dropped
            Err(_) => return Ok(()),
        };

        let game = self
            .try_establish_game_client(user.clone(), event_tx, message)
            .await
            .context("failed to establish game from matchmaking")?;
        _ = self.set_game(game);

        // TODO: Publish game matchmaking complete and send setup events
        Ok(())
    }

    pub async fn try_complete_create_game(
        &self,
        user: MinimalUserDto,
        attributes: HashMap<String, String>,
        setting: GameSettings,
        event_tx: mpsc::UnboundedSender<GameManagerEvent>,
    ) -> anyhow::Result<()> {
        let public = setting.contains(GameSettings::OPEN_TO_MATCHMAKING);

        let host_player = IrohGamePlayer {
            addr: self.endpoint.id(),
            actor: None,
            user: user.clone(),
        };

        let players = vec![host_player];

        // TODO: Randomly generated seed
        let seed = 1;

        let state = IrohGameState::new(setting, attributes.clone(), seed);
        let game = HostIrohGame {
            event_tx,
            host_addr: self.endpoint.addr(),
            players,
            state,
        };

        let state_snapshot = game.state.clone();

        // Add flow:
        // - Subscribe the existing player to the added player (Not needed for host, they are already subscribed)
        // - Notify all players except the joiner of the joining player (Not needed for host, nobody to notify)
        // - Send the game setup message (Done)
        // - Send updated game notification (Done)

        {
            let setup_event = game.create_setup_event(GameSetupEventContext::Created);
            game.emit_game_event_to_self(GameManagerEvent::GameSetup(setup_event))?;

            let mut game = self.set_game(IrohGame::Host(game));
            let game = game
                .ensure_host_mut()
                .context("game somehow became non host game immediately after being set")?;

            // The update is sent to everyone including the player themselves because
            // they are subscribed to themselves as part of the login process
            game.emit_game_event(GameManagerEvent::UserSubscriptionUpdate(
                UserSubscriptionUpdateEvent {
                    data: UserSubscriptionData { game: Some(1) },
                    user,
                },
            ))
            .context("failed to send subscription update")?;
        }

        // Match is announced to the network
        if public {
            self.announce_match(self.endpoint.addr(), state_snapshot)
                .await?;
        }

        Ok(())
    }
}

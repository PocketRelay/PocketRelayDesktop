use std::sync::Arc;

use anyhow::Context;
use iroh::{Endpoint, EndpointAddr, EndpointId, endpoint::presets::Minimal};
use iroh_gossip::GossipSender;
use pocket_relay_desktop_local_socket_tunnel::SocketTunnelPool;
use pocket_relay_desktop_services::{
    models::{game_rules::RuleSet, users::MinimalUserDto},
    services::game_manager::GameManagerEvent,
};
use tokio::sync::{MappedMutexGuard, Mutex, MutexGuard, mpsc, oneshot};
use tokio_util::codec::{FramedRead, FramedWrite};

use crate::{
    game::{
        GameIneligibleReason, IrohGame, IrohGameActorAccepted, IrohGamePlayer,
        IrohGamePlayerSnapshot, IrohGameState,
    },
    game_protocol::{self, GameProtocolActor, GameProtocolActorRef, request_response},
    game_protocol_actor::create_game_protocol_actor_writer,
    game_protocol_codec::{GameProtocolCodec, GameProtocolMessage, GameProtocolMessageJoin},
    gossip::{AnnounceGameMessage, AnnounceMatchmakingMessage, GossipMessage},
};

#[derive(Debug)]
pub struct IrohGameManagerState {
    endpoint: Endpoint,
    pub game: Mutex<Option<IrohGame>>,
    gossip_tx: Mutex<GossipSender>,
    matchmaking: Mutex<Option<MatchmakingState>>,
    pub pool: Arc<SocketTunnelPool>,
}

impl IrohGameManagerState {
    pub fn new(endpoint: Endpoint, gossip_tx: GossipSender, pool: Arc<SocketTunnelPool>) -> Self {
        Self {
            endpoint,
            game: Mutex::new(None),
            gossip_tx: Mutex::new(gossip_tx),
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
        let matchmaking = &mut *self.matchmaking.lock().await;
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
            let game = &mut *self.game.lock().await;
            let game = match game.as_ref() {
                Some(value) => value,

                // Not in a game
                None => return Ok(()),
            };

            if game.check_joinable().is_err() {
                return Ok(());
            }

            (game.host_addr.clone(), game.state.clone())
        };

        // TODO: Check that the game is not full before responding to the announcement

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
            let value = &mut *self.matchmaking.lock().await;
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
    pub async fn cancel_matchmaking(&self) {
        let value = &mut *self.matchmaking.lock().await;
        *value = None;
    }

    /// Sets the active [IrohGame] instance returning the guarded value
    pub async fn set_game(&self, game: IrohGame) -> MappedMutexGuard<'_, IrohGame> {
        let value = self.game.lock().await;
        MutexGuard::map(value, |guard| guard.insert(game))
    }

    /// Forwards a game manager message received over the network through the
    /// game event channel
    pub async fn forward_game_manager_event(
        &self,
        game_event: GameManagerEvent,
    ) -> anyhow::Result<()> {
        let game = &mut *self.game.lock().await;
        let game = match game {
            Some(game) => game,
            None => anyhow::bail!("no active game"),
        };

        game.event_tx
            .send(game_event)
            .context("event channel closed")?;

        Ok(())
    }

    /// Attempts to accept an actor into the game (Host only)
    pub async fn try_accept_actor(
        &self,
        addr: EndpointId,
        actor: GameProtocolActorRef,
        user: MinimalUserDto,
    ) -> Result<IrohGameActorAccepted, GameIneligibleReason> {
        let game = &mut *self.game.lock().await;
        let game = match game.as_mut() {
            Some(value) => value,
            None => return Err(GameIneligibleReason::NoGame),
        };

        game.check_joinable()?;

        let index = game.players.len();
        game.players.push(IrohGamePlayer {
            addr,
            actor: Some(actor),
            user,
        });

        let state = game.state.clone();
        let players = game
            .players
            .iter()
            .map(|player| IrohGamePlayerSnapshot {
                addr: player.addr,
                user: player.user.clone(),
            })
            .collect();

        Ok(IrohGameActorAccepted {
            index,
            state,
            players,
        })
    }

    /// Attempts to establish a joined slot in a game to construct a game instance
    pub async fn try_establish_game(
        self: &Arc<Self>,
        user: MinimalUserDto,
        event_tx: mpsc::UnboundedSender<GameManagerEvent>,
        game_message: AnnounceGameMessage,
    ) -> anyhow::Result<IrohGame> {
        let host_connection = self
            .endpoint
            .connect(game_message.host.clone(), game_protocol::ALPN)
            .await?;

        let (write, read) = host_connection.accept_bi().await.unwrap();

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

        let mut players: Vec<IrohGamePlayer> = game_joined
            .players
            .into_iter()
            .map(|player| IrohGamePlayer {
                addr: player.addr,
                user: player.user,
                actor: None,
            })
            .collect();

        // Transfer the host connection to an actor and update the host player
        if let Some(host) = players.first_mut() {
            let msg_tx = create_game_protocol_actor_writer(write);
            let actor = GameProtocolActor::new(host_connection, read, msg_tx, self.clone());
            let actor_ref = actor.actor_ref.clone();

            actor.start();

            host.actor = Some(actor_ref);
        }

        let game = IrohGame {
            host: false,
            host_addr: game_message.host,
            players,
            event_tx,
            state: IrohGameState {
                state: game_joined.state,
                setting: game_joined.setting,
                attributes: game_joined.attributes,
                seed: game_joined.seed,
            },
        };

        Ok(game)
    }
}

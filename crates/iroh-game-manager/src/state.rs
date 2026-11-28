use std::{collections::HashMap, sync::Arc};

use iroh::{Endpoint, EndpointAddr, EndpointId};
use iroh_gossip::GossipSender;
use pocket_relay_desktop_local_socket_tunnel::SocketTunnelPool;
use pocket_relay_desktop_services::models::{game_manager::GameSettings, game_rules::RuleSet};
use tokio::sync::{Mutex, oneshot};

use crate::{
    game::{AcceptActorResult, IrohGame, IrohGamePlayer, MAX_PLAYERS},
    game_protocol::{self, GameProtocolActorRef},
    gossip::{AnnounceGameMessage, AnnounceMatchmakingMessage, GossipMessage},
};

#[derive(Debug)]
pub struct IrohGameManagerState {
    endpoint: Endpoint,
    game: Mutex<Option<IrohGame>>,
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
    pub async fn announce_matchmaking(&self, rules: Vec<(String, String)>) -> anyhow::Result<()> {
        let message = GossipMessage::AnnounceMatchmaking(AnnounceMatchmakingMessage { rules });
        let message = serde_json::to_vec(&message)?;

        let gossip_tx = &mut *self.gossip_tx.lock().await;
        gossip_tx.broadcast(message.into()).await?;

        Ok(())
    }

    pub async fn announce_match(
        &self,
        host: EndpointAddr,
        attributes: HashMap<String, String>,
        setting: GameSettings,
    ) -> anyhow::Result<()> {
        let message = GossipMessage::AnnounceGame(AnnounceGameMessage {
            host,
            attributes,
            setting,
        });
        let message = serde_json::to_vec(&message)?;

        let gossip_tx = &mut *self.gossip_tx.lock().await;
        gossip_tx.broadcast(message.into()).await?;

        Ok(())
    }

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

    pub async fn try_response_matchmaking_announce(
        &self,
        message: AnnounceMatchmakingMessage,
    ) -> anyhow::Result<()> {
        let (host_addr, attributes, setting) = {
            let game = &mut *self.game.lock().await;

            let game = match game.as_ref() {
                Some(value) => value,

                // Not in a game
                None => return Ok(()),
            };

            let full = game.players.len() == MAX_PLAYERS;
            if full {
                return Ok(());
            }

            (
                game.host_addr.clone(),
                game.attributes.clone(),
                game.setting,
            )
        };

        // TODO: Check that the game is not full before responding to the announcement

        let game_rules = RuleSet::new(message.rules);

        let matches = game_rules.matches(&attributes);
        if matches {
            self.announce_match(host_addr, attributes, setting).await?;
        }

        Ok(())
    }

    pub async fn begin_matchmaking(
        &self,
        rules: RuleSet,
        tx: oneshot::Sender<AnnounceGameMessage>,
    ) {
        let value = &mut *self.matchmaking.lock().await;
        *value = Some(MatchmakingState {
            target_rules: rules,
            notifier: Some(tx),
        });
    }

    pub async fn cancel_matchmaking(&self) {
        let value = &mut *self.matchmaking.lock().await;
        *value = None;
    }

    pub async fn set_game(&self, game: IrohGame) {
        let value = &mut *self.game.lock().await;
        *value = Some(game);
    }

    pub async fn try_accept_actor(
        &self,
        addr: EndpointId,
        actor: GameProtocolActorRef,
    ) -> anyhow::Result<AcceptActorResult> {
        let game = &mut *self.game.lock().await;
        let game = match game.as_mut() {
            Some(value) => value,
            None => anyhow::bail!("cannot accept an actor, no game is present"),
        };

        let full = game.players.len() == MAX_PLAYERS;
        if full {
            return Ok(AcceptActorResult::FullGame);
        }

        game.players.push(IrohGamePlayer {
            addr,
            actor: Some(actor),
        });

        Ok(AcceptActorResult::Accepted)
    }

    pub async fn try_establish_game(
        &self,
        game_message: AnnounceGameMessage,
    ) -> anyhow::Result<IrohGame> {
        let host_connection = self
            .endpoint
            .connect(game_message.host, game_protocol::ALPN)
            .await?;

        // TODO: Send join message
        // Read result
        // Accept game if possible

        todo!()
    }
}

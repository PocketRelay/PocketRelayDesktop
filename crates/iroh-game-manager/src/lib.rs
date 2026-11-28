use std::{collections::HashMap, io::ErrorKind::Deadlock, sync::Arc};

use futures::StreamExt;
use iroh::{Endpoint, EndpointAddr, endpoint::presets, protocol::Router};
use iroh_gossip::{Gossip, GossipReceiver, GossipSender, GossipTopic, Message, TopicId};
use pocket_relay_desktop_local_socket_tunnel::{
    SocketMessage, SocketTunnelPool, SocketTunnelPoolOwner,
};
use pocket_relay_desktop_services::{
    models::{
        game_manager::{GameId, GameSettings, GameState},
        game_rules::RuleSet,
        users::UserId,
    },
    services::game_manager::{GameManagerGame, GameManagerService},
};
use tokio::sync::{Mutex, mpsc, oneshot};

use crate::{
    game::{IrohGame, IrohGamePlayer},
    game_protocol::GameProtocolHandler,
    gossip::{AnnounceGameMessage, GossipMessage, TOPIC_ID},
    state::IrohGameManagerState,
};

pub mod game;
pub mod game_protocol;
pub mod gossip;
pub mod state;

pub struct IrohGameManager {
    endpoint: Endpoint,

    router: Router,

    /// Shared state of the game manager
    state: Arc<IrohGameManagerState>,
}

impl IrohGameManager {
    pub async fn create(pool: SocketTunnelPoolOwner) -> anyhow::Result<IrohGameManager> {
        let endpoint = Endpoint::builder(presets::N0).bind().await?;
        tracing::debug!("iroh endpoint established: {}", endpoint.id());

        // Gossip protocol for matchmaking
        let gossip: Gossip = Gossip::builder().spawn(endpoint.clone());

        let topic = gossip.subscribe(TOPIC_ID, vec![]).await?;
        let (gossip_tx, gossip_rx) = topic.split();

        let state = Arc::new(IrohGameManagerState::new(
            endpoint.clone(),
            gossip_tx,
            pool.pool.clone(),
        ));

        // Router for routing protocol connections
        let router = Router::builder(endpoint.clone())
            .accept(iroh_gossip::ALPN, gossip.clone())
            .accept(game_protocol::ALPN, GameProtocolHandler::new(state.clone()))
            .spawn();

        tokio::spawn(Self::handle_gossip_events(gossip_rx, state.clone()));

        Ok(Self {
            endpoint,
            router,
            state,
        })
    }

    async fn handle_gossip_events(mut gossip_rx: GossipReceiver, state: Arc<IrohGameManagerState>) {
        while let Some(message) = gossip_rx.next().await {
            let event = match message {
                Ok(value) => value,
                Err(error) => {
                    tracing::error!(?error, "failed to get gossip event");
                    return;
                }
            };

            match event {
                iroh_gossip::Event::NeighborUp(public_key) => {
                    tracing::debug!(?public_key, "gossip neighbor up");
                }
                iroh_gossip::Event::NeighborDown(public_key) => {
                    tracing::debug!(?public_key, "gossip neighbor down");
                }
                iroh_gossip::Event::Received(message) => {
                    if let Err(error) = Self::handle_gossip_message(&state, message).await {
                        tracing::error!(?error, "error processing gossip event");
                    }
                }
                iroh_gossip::Event::Lagged => {
                    tracing::debug!("gossip lagged");
                }
                _ => {}
            }
        }
    }

    async fn handle_gossip_message(
        state: &IrohGameManagerState,
        message: Message,
    ) -> anyhow::Result<()> {
        let message: GossipMessage = serde_json::from_slice(&message.content)?;

        match message {
            GossipMessage::AnnounceGame(message) => state.try_complete_matchmaking(message).await,
            GossipMessage::AnnounceMatchmaking(message) => {
                state.try_response_matchmaking_announce(message).await
            }
        }
    }
}

#[async_trait::async_trait]
impl GameManagerService for IrohGameManager {
    async fn create_game(
        &self,
        attributes: HashMap<String, String>,
        setting: GameSettings,
    ) -> anyhow::Result<GameManagerGame> {
        let public = setting.contains(GameSettings::OPEN_TO_MATCHMAKING);
        let (event_tx, event_rx) = mpsc::unbounded_channel();

        let host_player = IrohGamePlayer {
            addr: self.endpoint.id(),
            actor: None,
        };

        let players = vec![host_player];

        let game = IrohGame {
            host: true,
            host_addr: self.endpoint.addr(),
            players,
            event_tx,
            state: GameState::default(),
            setting,
            attributes: attributes.clone(),
            // TODO: Randomly generate seed
            seed: 1,
        };

        self.state.set_game(game).await;

        if public {
            self.state
                .announce_match(self.endpoint.addr(), attributes, setting)
                .await?;
        }

        Ok(GameManagerGame { events: event_rx })
    }

    async fn begin_matchmaking(&self, rules: Vec<(String, String)>) -> anyhow::Result<()> {
        // Announce to the network we are matchmaking
        self.state.announce_matchmaking(rules.clone()).await?;

        // Start background channel for completing matchmaking
        let (tx, rx) = oneshot::channel::<AnnounceGameMessage>();

        let rules = RuleSet::new(rules);
        self.state.begin_matchmaking(rules, tx).await;

        let state = self.state.clone();

        tokio::spawn(async move {
            let message = match rx.await {
                Ok(value) => value,

                // Matchmaking was cancelled since the sender was dropped
                Err(_) => return,
            };

            let game = match state.try_establish_game(message).await {
                Ok(value) => value,
                Err(error) => {
                    tracing::error!(?error, "failed to establish game from matchmaking");
                    // TODO: Return self to queue
                    return;
                }
            };

            // TODO: Try connecting to host and reserving slot, on reserve failure we must re-enter the
            // matchmaking queue
        });

        Ok(())
    }

    async fn cancel_matchmaking(&self) -> anyhow::Result<()> {
        self.state.cancel_matchmaking().await;
        Ok(())
    }

    async fn set_game_settings(
        &self,
        game_id: GameId,
        settings: GameSettings,
    ) -> anyhow::Result<()> {
        // TODO: Update tracked game state and notify peers
        Ok(())
    }

    async fn set_game_attributes(
        &self,
        game_id: GameId,
        attributes: HashMap<String, String>,
    ) -> anyhow::Result<()> {
        // TODO: Update tracked game state and notify peers
        Ok(())
    }

    async fn set_game_state(&self, game_id: GameId, state: GameState) -> anyhow::Result<()> {
        // TODO: Update tracked game state and notify peers
        Ok(())
    }

    async fn remove_player(&self, game_id: GameId, player_id: UserId) -> anyhow::Result<()> {
        // TODO: Update tracked game state and notify peers
        Ok(())
    }

    async fn add_admin_player(&self, game_id: GameId, player_id: UserId) -> anyhow::Result<()> {
        // TODO: Update tracked game state and notify peers
        Ok(())
    }
}

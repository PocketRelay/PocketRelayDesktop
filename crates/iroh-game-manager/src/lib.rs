use crate::{
    game::IrohGame,
    game_protocol::GameProtocolHandler,
    gossip::{AnnounceGameMessage, GossipMessage, TOPIC_ID},
    state::IrohGameManagerState,
    tunnel_forwarder::forward_tunnel_messages,
};
use distributed_topic_tracker::{
    AutoDiscoveryGossip, GossipReceiver, GossipSender, RecordPublisher,
};
use ed25519_dalek::SigningKey;
use futures::StreamExt;
use iroh::{Endpoint, endpoint::presets, protocol::Router};
use iroh_gossip::{Gossip, Message};
use parking_lot::{MappedRwLockWriteGuard, RwLockWriteGuard};
use pocket_relay_desktop_local_socket_tunnel::SocketTunnelPoolOwner;
use pocket_relay_desktop_services::{
    models::{
        game_manager::{GameId, GameSettings, GameState},
        users::{MinimalUserDto, UserDto, UserId},
    },
    services::game_manager::{
        GameAttributesChangeEvent, GameManagerEvent, GameManagerGame, GameManagerService,
        GameSettingsChangeEvent, GameStateChangeEvent, MatchmakingChannel,
    },
};
use std::{collections::HashMap, sync::Arc};
use tokio::sync::{mpsc, oneshot};

pub mod game;
pub mod game_protocol;
pub mod game_protocol_actor;
pub mod game_protocol_codec;
pub mod gossip;
pub mod state;
pub mod tunnel_forwarder;

pub struct IrohGameManager {
    #[allow(unused)]
    router: Router,

    /// Shared state of the game manager
    state: Arc<IrohGameManagerState>,
}

impl IrohGameManager {
    pub async fn create(pool: SocketTunnelPoolOwner) -> anyhow::Result<IrohGameManager> {
        let endpoint = Endpoint::builder(presets::N0).bind().await?;
        tracing::debug!("iroh endpoint established: {}", endpoint.id());

        let secret_key = endpoint.secret_key();
        let signing_key = SigningKey::from_bytes(&secret_key.to_bytes());

        // Gossip protocol for matchmaking
        let gossip: Gossip = Gossip::builder().spawn(endpoint.clone());

        let initial_secret = b"my-initial-secret".to_vec();
        let record_publisher = RecordPublisher::new(
            distributed_topic_tracker::TopicId::new(TOPIC_ID),
            signing_key.clone(),
            None,
            initial_secret,
            distributed_topic_tracker::Config::default(),
        );

        let topic = gossip
            .subscribe_and_join_with_auto_discovery_no_wait(record_publisher)
            .await?;
        let (gossip_tx, gossip_rx) = topic.split().await?;

        let state = Arc::new(IrohGameManagerState::new(
            endpoint.clone(),
            gossip_tx,
            pool.pool.clone(),
        ));

        // Forward the messages that come through the pool
        tokio::spawn(forward_tunnel_messages(state.clone(), pool));

        // Router for routing protocol connections
        let router = Router::builder(endpoint)
            .accept(iroh_gossip::ALPN, gossip.clone())
            .accept(game_protocol::ALPN, GameProtocolHandler::new(state.clone()))
            .spawn();

        tokio::spawn(Self::handle_gossip_events(gossip_rx, state.clone()));

        Ok(Self { router, state })
    }

    async fn handle_gossip_events(mut gossip_rx: GossipReceiver, state: Arc<IrohGameManagerState>) {
        while let Ok(event) = gossip_rx.next().await {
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

    fn borrow_game(&self) -> anyhow::Result<MappedRwLockWriteGuard<'_, IrohGame>> {
        let game = self.state.game.write();
        RwLockWriteGuard::try_map(game, |guard| guard.as_mut())
            .map_err(|_guard| anyhow::anyhow!("not in a game"))
    }
}

#[async_trait::async_trait]
impl GameManagerService for IrohGameManager {
    async fn create_game(
        &self,
        user: UserDto,
        attributes: HashMap<String, String>,
        setting: GameSettings,
    ) -> anyhow::Result<GameManagerGame> {
        let (event_tx, event_rx) = mpsc::unbounded_channel();
        let user = MinimalUserDto {
            id: user.id,
            username: user.username,
        };

        self.state
            .try_complete_create_game(user, attributes, setting, event_tx)
            .await?;

        Ok(GameManagerGame { events: event_rx })
    }

    async fn begin_matchmaking(
        &self,
        user: UserDto,
        rules: Vec<(String, String)>,
    ) -> anyhow::Result<MatchmakingChannel> {
        let (event_tx, event_rx) = mpsc::unbounded_channel();

        // Start background channel for completing matchmaking
        let (tx, rx) = oneshot::channel::<AnnounceGameMessage>();
        self.state.begin_matchmaking(rules, tx).await?;

        let user = MinimalUserDto {
            id: user.id,
            username: user.username,
        };

        let state = self.state.clone();
        tokio::spawn(async move {
            if let Err(error) = state
                .try_complete_matchmaking_client(user, event_tx, rx)
                .await
            {
                tracing::error!(?error, "failed to complete matchmaking");
            }
        });

        Ok(MatchmakingChannel { events: event_rx })
    }

    async fn cancel_matchmaking(&self) -> anyhow::Result<()> {
        self.state.cancel_matchmaking();
        Ok(())
    }

    async fn set_game_settings(
        &self,
        _game_id: GameId,
        settings: GameSettings,
    ) -> anyhow::Result<()> {
        let game = &mut *self.borrow_game()?;
        let game = game.ensure_host_mut()?;

        game.state.setting = settings;
        game.emit_game_event(GameManagerEvent::GameSettingsChange(
            GameSettingsChangeEvent { settings },
        ))?;

        Ok(())
    }

    async fn set_game_attributes(
        &self,
        _game_id: GameId,
        attributes: HashMap<String, String>,
    ) -> anyhow::Result<()> {
        let game = &mut *self.borrow_game()?;
        let game = game.ensure_host_mut()?;

        game.state.attributes = attributes.clone();
        game.emit_game_event(GameManagerEvent::GameAttributesChange(
            GameAttributesChangeEvent { attributes },
        ))?;

        Ok(())
    }

    async fn set_game_state(&self, _game_id: GameId, state: GameState) -> anyhow::Result<()> {
        let game = &mut *self.borrow_game()?;
        let game = game.ensure_host_mut()?;

        game.state.state = state;
        game.emit_game_event(GameManagerEvent::GameStateChange(GameStateChangeEvent {
            state,
        }))?;

        Ok(())
    }

    async fn remove_player(&self, _game_id: GameId, _player_id: UserId) -> anyhow::Result<()> {
        let game = &mut *self.borrow_game()?;
        let _game = game.ensure_host_mut()?;

        // TODO: Update tracked game state and notify peers
        Ok(())
    }

    async fn add_admin_player(&self, _game_id: GameId, _player_id: UserId) -> anyhow::Result<()> {
        let game = &mut *self.borrow_game()?;
        let _game = game.ensure_host_mut()?;

        // TODO: Update tracked game state and notify peers
        Ok(())
    }
}

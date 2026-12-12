use std::{collections::HashMap, sync::Arc};

use futures::StreamExt;
use iroh::{Endpoint, endpoint::presets, protocol::Router};
use iroh_gossip::{Gossip, GossipReceiver, Message};
use pocket_relay_desktop_local_socket_tunnel::SocketTunnelPoolOwner;
use pocket_relay_desktop_services::{
    models::{
        game_manager::{GameId, GameSettings, GameState},
        users::{MinimalUserDto, UserDto, UserId},
    },
    services::game_manager::{
        GameAttributesChangeEvent, GameManagerEvent, GameManagerGame, GameManagerService,
        GameSettingsChangeEvent, GameSetupEventContext, GameStateChangeEvent, MatchmakingChannel,
    },
};
use tokio::sync::{MappedMutexGuard, MutexGuard, mpsc, oneshot};

use crate::{
    game::{IrohGame, IrohGamePlayer, IrohGameState},
    game_protocol::GameProtocolHandler,
    gossip::{AnnounceGameMessage, GossipMessage, TOPIC_ID},
    state::IrohGameManagerState,
};

pub mod game;
pub mod game_protocol;
pub mod game_protocol_actor;
pub mod game_protocol_codec;
pub mod gossip;
pub mod state;

pub struct IrohGameManager {
    endpoint: Endpoint,

    #[allow(unused)]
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

    async fn borrow_game(&self) -> anyhow::Result<MappedMutexGuard<'_, IrohGame>> {
        let game = self.state.game.lock().await;
        MutexGuard::try_map(game, |guard| guard.as_mut())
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
        let public = setting.contains(GameSettings::OPEN_TO_MATCHMAKING);
        let (event_tx, event_rx) = mpsc::unbounded_channel();

        let host_player = IrohGamePlayer {
            addr: self.endpoint.id(),
            actor: None,
            user: MinimalUserDto {
                id: user.id,
                username: user.username,
            },
        };

        let players = vec![host_player];

        // TODO: Randomly generated seed
        let seed = 1;

        let game = IrohGame {
            host: true,
            host_addr: self.endpoint.addr(),
            players,
            event_tx,
            state: IrohGameState::new(setting, attributes.clone(), seed),
        };

        let state_snapshot = game.state.clone();

        // Add flow:
        // - Subscribe the existing player to the added player
        // - Notify all players except the joiner of the joining player
        // - Send the game setup message

        {
            let game = &*self.state.set_game(game).await;
            game.emit_game_event_to_self(GameManagerEvent::GameSetup(
                game.create_setup_event(GameSetupEventContext::Created),
            ))?;
        }

        if public {
            self.state
                .announce_match(self.endpoint.addr(), state_snapshot)
                .await?;
        }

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

        let state = self.state.clone();

        tokio::spawn(async move {
            let message = match rx.await {
                Ok(value) => value,

                // Matchmaking was cancelled since the sender was dropped
                Err(_) => return,
            };

            let game = match state
                .try_establish_game(
                    MinimalUserDto {
                        id: user.id,
                        username: user.username,
                    },
                    event_tx,
                    message,
                )
                .await
            {
                Ok(value) => value,
                Err(error) => {
                    tracing::error!(?error, "failed to establish game from matchmaking");
                    // TODO: Return self to queue
                    return;
                }
            };

            // TODO Flow:
            // - Send add user subs to subscribe all existing players to the new player
            // - Notify all other players of join
            // - Send game setup message (Done)

            {
                let game = &*state.set_game(game).await;
                if let Err(error) = game.emit_game_event(GameManagerEvent::GameSetup(
                    game.create_setup_event(GameSetupEventContext::Matchmaking),
                )) {
                    tracing::error!(?error, "failed to send setup event");
                    // TODO: Return self to queue
                    return;
                }
            }

            // TODO: Publish game matchmaking complete and send setup events
        });

        Ok(MatchmakingChannel { events: event_rx })
    }

    async fn cancel_matchmaking(&self) -> anyhow::Result<()> {
        self.state.cancel_matchmaking().await;
        Ok(())
    }

    async fn set_game_settings(
        &self,
        _game_id: GameId,
        settings: GameSettings,
    ) -> anyhow::Result<()> {
        let game = &mut *self.borrow_game().await?;
        game.ensure_is_host()?;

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
        let game = &mut *self.borrow_game().await?;
        game.ensure_is_host()?;

        game.state.attributes = attributes.clone();
        game.emit_game_event(GameManagerEvent::GameAttributesChange(
            GameAttributesChangeEvent { attributes },
        ))?;

        Ok(())
    }

    async fn set_game_state(&self, _game_id: GameId, state: GameState) -> anyhow::Result<()> {
        let game = &mut *self.borrow_game().await?;
        game.ensure_is_host()?;

        game.state.state = state;
        game.emit_game_event(GameManagerEvent::GameStateChange(GameStateChangeEvent {
            state,
        }))?;

        Ok(())
    }

    async fn remove_player(&self, _game_id: GameId, _player_id: UserId) -> anyhow::Result<()> {
        let game = &mut *self.borrow_game().await?;
        game.ensure_is_host()?;

        // TODO: Update tracked game state and notify peers
        Ok(())
    }

    async fn add_admin_player(&self, _game_id: GameId, _player_id: UserId) -> anyhow::Result<()> {
        let game = &mut *self.borrow_game().await?;
        game.ensure_is_host()?;

        // TODO: Update tracked game state and notify peers
        Ok(())
    }
}

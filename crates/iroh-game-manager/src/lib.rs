use std::{collections::HashMap, io::ErrorKind::Deadlock, sync::Arc};

use futures::StreamExt;
use iroh::{Endpoint, EndpointAddr, endpoint::presets, protocol::Router};
use iroh_gossip::{Gossip, GossipReceiver, GossipSender, GossipTopic, Message, TopicId};
use pocket_relay_desktop_services::{
    models::{
        game_manager::{GameId, GameSettings, GameState},
        game_rules::RuleSet,
        users::UserId,
    },
    services::game_manager::GameManagerService,
};
use serde::{Deserialize, Serialize};
use tokio::sync::{Mutex, oneshot};

use crate::gossip::{AnnounceGameMessage, AnnounceMatchmakingMessage, GossipMessage, TOPIC_ID};

pub mod gossip;

pub struct IrohGameManager {
    endpoint: Endpoint,
    gossip: Gossip,
    router: Router,

    /// Shared state of the game manager
    state: Arc<IrohGameManagerState>,
}

struct IrohGameManagerState {
    gossip_tx: Mutex<GossipSender>,

    matchmaking: Mutex<Option<MatchmakingState>>,
}

struct MatchmakingState {
    /// The rule set the user is searching for
    target_rules: RuleSet,
    /// Channel to notify the matchmaker when a matching game is found
    notifier: Option<oneshot::Sender<AnnounceGameMessage>>,
}

impl IrohGameManagerState {
    async fn announce_matchmaking(&self, rules: Vec<(String, String)>) -> anyhow::Result<()> {
        let message = GossipMessage::AnnounceMatchmaking(AnnounceMatchmakingMessage { rules });
        let message = serde_json::to_vec(&message)?;

        let gossip_tx = &mut *self.gossip_tx.lock().await;
        gossip_tx.broadcast(message.into()).await?;

        Ok(())
    }

    async fn announce_match(
        &self,
        players: Vec<EndpointAddr>,
        attributes: HashMap<String, String>,
        setting: GameSettings,
    ) -> anyhow::Result<()> {
        let message = GossipMessage::AnnounceGame(AnnounceGameMessage {
            players,
            attributes,
            setting,
        });
        let message = serde_json::to_vec(&message)?;

        let gossip_tx = &mut *self.gossip_tx.lock().await;
        gossip_tx.broadcast(message.into()).await?;

        Ok(())
    }

    async fn try_complete_matchmaking(&self, message: AnnounceGameMessage) -> anyhow::Result<()> {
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

    async fn try_response_matchmaking_announce(
        &self,
        message: AnnounceMatchmakingMessage,
    ) -> anyhow::Result<()> {
        let has_game = false; // TODO: Derive from game state instead
        if !has_game {
            return Ok(());
        }

        // TODO: Use actual game data
        let players = vec![];
        let setting = GameSettings::empty();
        let game_attributes: HashMap<String, String> = Default::default();

        let game_rules = RuleSet::new(message.rules);

        let matches = game_rules.matches(&game_attributes);
        if matches {
            self.announce_match(players, game_attributes.clone(), setting)
                .await?;
        }

        Ok(())
    }

    async fn begin_matchmaking(&self, rules: RuleSet, tx: oneshot::Sender<AnnounceGameMessage>) {
        let value = &mut *self.matchmaking.lock().await;
        *value = Some(MatchmakingState {
            target_rules: rules,
            notifier: Some(tx),
        });
    }
    async fn cancel_matchmaking(&self) {
        let value = &mut *self.matchmaking.lock().await;
        *value = None;
    }
}

impl IrohGameManager {
    pub async fn create() -> anyhow::Result<IrohGameManager> {
        let endpoint = Endpoint::builder(presets::N0).bind().await?;
        tracing::debug!("iroh endppoint established: {}", endpoint.id());

        // Gossip protocol for matchmaking
        let gossip: Gossip = Gossip::builder().spawn(endpoint.clone());

        // Router for routing protocol connections
        let router = Router::builder(endpoint.clone())
            .accept(iroh_gossip::ALPN, gossip.clone())
            .spawn();

        let topic = gossip.subscribe(TOPIC_ID, vec![]).await?;
        let (gossip_tx, gossip_rx) = topic.split();

        let state = Arc::new(IrohGameManagerState {
            gossip_tx: Mutex::new(gossip_tx),
            matchmaking: Mutex::new(None),
        });

        tokio::spawn(Self::handle_gossip_events(gossip_rx, state.clone()));

        Ok(Self {
            endpoint,
            gossip,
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
    ) -> anyhow::Result<()> {
        // TODO: Create game

        let public = setting.contains(GameSettings::OPEN_TO_MATCHMAKING);

        // TODO: Derive from real game attributes
        let host = self.endpoint.addr();
        let players = vec![host];

        if public {
            self.state
                .announce_match(players, attributes.clone(), setting)
                .await?;
        }

        Ok(())
    }

    async fn begin_matchmaking(&self, rules: Vec<(String, String)>) -> anyhow::Result<()> {
        // Announce to the network we are matchmaking
        self.state.announce_matchmaking(rules.clone()).await?;

        // Start background channel for completing matchmaking
        let (tx, rx) = oneshot::channel::<AnnounceGameMessage>();

        let rules = RuleSet::new(rules);
        self.state.begin_matchmaking(rules, tx).await;

        tokio::spawn(async move {
            let value = match rx.await {
                Ok(value) => value,

                // Matchmaking was cancelled since the sender was dropped
                Err(_) => return,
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

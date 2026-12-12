use std::collections::HashMap;

use serde::{Deserialize, Serialize};
use tokio::sync::mpsc;

use crate::models::{
    game_manager::{GameId, GameSettings, GameState},
    users::{MinimalUserDto, UserDto, UserId},
};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum GameManagerEvent {
    /// Sent to players upon game setup complete
    GameSetup(GameSetupEvent),

    /// Adds a subscription to a user
    AddUserSub(AddUserSubEvent),

    /// Notifies that a player has begun joining
    PlayerJoining(PlayerJoiningEvent),

    /// Player state change notification
    PlayerStateChange,

    /// Player join completion notification
    PlayerJoinComplete,

    /// Player added to the admin list
    AddAdminPlayer,

    PlayerRemoved,

    RemoveUserSub,

    AdminListChanged,

    GameReportingIdChange,

    GameStateChange(GameStateChangeEvent),
    GameSettingsChange(GameSettingsChangeEvent),
    GameAttributesChange(GameAttributesChangeEvent),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum GameSetupEventContext {
    Created,
    Matchmaking,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GameSetupEvent {
    pub context: GameSetupEventContext,
    pub state: GameState,
    pub settings: GameSettings,
    pub attributes: HashMap<String, String>,
    pub reporting_id: u64,
    pub seed: u32,
    pub player_data: Vec<GameSetupEventPlayerData>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GameSetupEventPlayerData {
    pub user: MinimalUserDto,
    pub slot: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AddUserSubEvent {}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PlayerJoiningEvent {
    pub user: MinimalUserDto,
    pub slot: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GameStateChangeEvent {
    pub state: GameState,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GameSettingsChangeEvent {
    pub settings: GameSettings,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GameAttributesChangeEvent {
    pub attributes: HashMap<String, String>,
}

pub struct GameManagerGame {
    pub events: mpsc::UnboundedReceiver<GameManagerEvent>,
}

pub struct MatchmakingChannel {
    pub events: mpsc::UnboundedReceiver<GameManagerEvent>,
}

/// Service for game management
#[async_trait::async_trait]
pub trait GameManagerService: Send + Sync + 'static {
    async fn create_game(
        &self,
        user: UserDto,
        attributes: HashMap<String, String>,
        setting: GameSettings,
    ) -> anyhow::Result<GameManagerGame>;

    async fn begin_matchmaking(
        &self,
        user: UserDto,
        rules: Vec<(String, String)>,
    ) -> anyhow::Result<MatchmakingChannel>;

    async fn cancel_matchmaking(&self) -> anyhow::Result<()>;

    async fn set_game_settings(
        &self,
        game_id: GameId,
        settings: GameSettings,
    ) -> anyhow::Result<()>;

    async fn set_game_attributes(
        &self,
        game_id: GameId,
        attributes: HashMap<String, String>,
    ) -> anyhow::Result<()>;

    async fn set_game_state(&self, game_id: GameId, state: GameState) -> anyhow::Result<()>;

    async fn remove_player(&self, game_id: GameId, player_id: UserId) -> anyhow::Result<()>;

    async fn add_admin_player(&self, game_id: GameId, player_id: UserId) -> anyhow::Result<()>;
}

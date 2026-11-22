use std::collections::HashMap;

use crate::models::{
    game_manager::{GameId, GameSettings, GameState},
    users::{AuthenticateDto, UserDto, UserId},
};

/// Service for game management
#[async_trait::async_trait]
pub trait GameManagerService: Send + Sync + 'static {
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

use pocket_relay_desktop_services::models::game_manager::{GameId, GameSettings, GameState};
use tdf::{TdfDeserialize, TdfMap, TdfSerialize};

/// Attributes map type
pub type AttrMap = TdfMap<String, String>;

#[derive(TdfDeserialize)]
pub struct SetAttributesRequest {
    /// The new game attributes
    #[tdf(tag = "ATTR")]
    pub attributes: AttrMap,
    /// The ID of the game to set the attributes for
    #[tdf(tag = "GID")]
    pub game_id: GameId,
}

#[derive(TdfDeserialize)]
pub struct SetStateRequest {
    #[tdf(tag = "GID")]
    pub game_id: GameId,
    #[tdf(tag = "GSTA", into = u8)]
    pub state: GameState,
}

#[derive(TdfDeserialize)]
pub struct SetSettingRequest {
    #[tdf(tag = "GID")]
    pub game_id: GameId,
    #[tdf(tag = "GSET", into = u16)]
    pub setting: GameSettings,
}

/// Message for a game state changing
#[derive(TdfSerialize)]
pub struct StateChange {
    /// The ID of the game
    #[tdf(tag = "GID")]
    pub id: GameId,
    /// The game state
    #[tdf(tag = "GSTA", into = u8)]
    pub state: GameState,
}

/// Message for a game reporting ID changing
#[derive(TdfSerialize)]
pub struct ReportingIdChange {
    /// The ID of the game
    #[tdf(tag = "GID")]
    pub id: GameId,
    /// The new game reporting ID
    #[tdf(tag = "GRID")]
    pub grid: u64,
}

/// Message for a game setting changing
#[derive(TdfSerialize)]
pub struct SettingChange {
    /// The game setting
    #[tdf(tag = "ATTR", into = u16)]
    pub settings: GameSettings,
    /// The ID of the game
    #[tdf(tag = "GID")]
    pub id: GameId,
}

/// Packet for game attribute changes
#[derive(TdfSerialize)]
pub struct AttributesChange {
    /// Borrowed game attributes map
    #[tdf(tag = "ATTR")]
    pub attributes: AttrMap,
    /// The id of the game the attributes have changed for
    #[tdf(tag = "GID")]
    pub id: GameId,
}

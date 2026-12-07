use pocket_relay_desktop_services::models::game_manager::{GameId, GameSettings, GameState};
use tdf::{TdfDeserialize, TdfMap};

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

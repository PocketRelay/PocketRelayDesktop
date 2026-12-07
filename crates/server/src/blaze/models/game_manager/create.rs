use pocket_relay_desktop_services::models::game_manager::{GameId, GameSettings};
use tdf::{TdfDeserialize, TdfSerialize};

use crate::blaze::models::game_manager::game_state::AttrMap;

/// Structure of the request for creating new games contains the
/// initial game attributes and game setting
#[derive(TdfDeserialize)]
pub struct CreateGameRequest {
    /// The games initial attributes
    #[tdf(tag = "ATTR")]
    pub attributes: AttrMap,
    /// The games initial setting
    #[tdf(tag = "GSET", into = u16)]
    pub setting: GameSettings,
}

/// Structure for the response to game creation which contains
/// the ID of the created game
#[derive(TdfSerialize)]
pub struct CreateGameResponse {
    /// The game ID
    #[tdf(tag = "GID")]
    pub game_id: GameId,
}

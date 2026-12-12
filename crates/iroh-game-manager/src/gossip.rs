use std::collections::HashMap;

use iroh::EndpointAddr;
use pocket_relay_desktop_services::models::game_manager::{GameSettings, GameState};
use serde::{Deserialize, Serialize};

pub const TOPIC_ID: &str = "pocket-relay:1";

#[derive(Debug, Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum GossipMessage {
    /// Announces a game to the network
    AnnounceGame(AnnounceGameMessage),

    /// Announces to the networking that they want to find a match
    AnnounceMatchmaking(AnnounceMatchmakingMessage),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AnnounceGameMessage {
    /// Addresses of the game host
    pub host: EndpointAddr,
    /// Current state of the game
    pub state: GameState,
    /// Attributes of the game
    pub attributes: HashMap<String, String>,
    /// Settings of the game
    pub setting: GameSettings,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct AnnounceMatchmakingMessage {
    /// Required matchmaking rules
    pub rules: Vec<(String, String)>,
}

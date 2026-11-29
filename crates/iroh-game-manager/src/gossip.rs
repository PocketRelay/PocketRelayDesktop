use std::collections::HashMap;

use iroh::EndpointAddr;
use iroh_gossip::TopicId;
use pocket_relay_desktop_services::models::game_manager::{GameSettings, GameState};
use serde::{Deserialize, Serialize};

// MD5 hash of "pocket-relay:1" for gossip topic ID
pub const TOPIC_ID: TopicId = TopicId::from_bytes(*b"cb4bf492f5eb6bb489cc7f2d1e961023");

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

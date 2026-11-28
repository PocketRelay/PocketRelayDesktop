use pocket_relay_desktop_services::models::{
    game_manager::{GameId, GameSettings, GameState},
    users::UserId,
};
use serde::Serialize;
use tdf::{
    Blob, GroupSlice, TdfDeserialize, TdfDeserializeOwned, TdfMap, TdfSerialize, TdfType, TdfTyped,
};

/// Attributes map type
pub type AttrMap = TdfMap<String, String>;

#[derive(Debug, Clone)]
#[repr(u16)]
#[allow(unused)]
pub enum GameManagerError {
    InvalidGameId = 0x2,
    GameFull = 0x4,
    PermissionDenied = 0x1e,
    PlayerNotFound = 0x65,
    AlreadyGameMember = 0x67,
    RemovePlayerFailed = 0x68,
    JoinPlayerFailed = 0x6c,
    AlreadyInQueue = 0x70,
    TeamFull = 0xff,
}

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

/// Structure of request to remove player from a game
#[derive(TdfDeserialize)]
pub struct RemovePlayerRequest {
    /// The ID of the game to remove from
    #[tdf(tag = "GID")]
    pub game_id: GameId,
    /// The ID of the player to remove
    #[tdf(tag = "PID")]
    pub player_id: UserId,
    // The reason the player was removed
    #[tdf(tag = "REAS")]
    pub reason: RemoveReason,
}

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

/// Structure of the request for starting matchmaking. Contains
/// the rule set that games must match in order to join
pub struct MatchmakingRequest {
    /// The matchmaking rule set
    pub rules: Vec<(String, String)>,
}

impl TdfDeserializeOwned for MatchmakingRequest {
    fn deserialize_owned(r: &mut tdf::TdfDeserializer<'_>) -> tdf::DecodeResult<Self> {
        r.until_tag(b"CRIT", TdfType::Group)?;
        let rule_count: usize = r.until_list_typed(b"RLST", TdfType::Group)?;

        let mut rules: Vec<(String, String)> = Vec::with_capacity(rule_count);
        for _ in 0..rule_count {
            let name: String = r.tag(b"NAME")?;
            let values_count: usize = r.until_list_typed(b"VALU", TdfType::String)?;
            if values_count < 1 {
                continue;
            }
            let value: String = String::deserialize_owned(r)?;
            if values_count > 1 {
                for _ in 1..rule_count {
                    Blob::skip(r)?;
                }
            }
            GroupSlice::deserialize_content_skip(r)?;
            rules.push((name, value));
        }

        Ok(Self { rules })
    }
}

/// Structure of the matchmaking response. This just contains
/// what normally would be a unique matchmaking ID but in this case
/// its just the session ID.
#[derive(TdfSerialize)]
pub struct MatchmakingResponse {
    /// The current session ID
    #[tdf(tag = "MSID")]
    pub id: UserId,
}

#[derive(TdfSerialize)]
pub struct PlayerRemoved {
    #[tdf(tag = "CNTX")]
    pub cntx: u8,
    #[tdf(tag = "GID")]
    pub game_id: GameId,
    #[tdf(tag = "PID")]
    pub player_id: UserId,
    #[tdf(tag = "REAS")]
    pub reason: RemoveReason,
}

#[derive(Default, Debug, Clone, Copy, TdfSerialize, TdfDeserialize, TdfTyped)]
#[repr(u8)]
pub enum RemoveReason {
    /// Hit timeout while joining
    JoinTimeout = 0x0,
    /// Player lost PTP connection
    PlayerConnectionLost = 0x1,
    /// Player lost connection with the Pocket Relay server
    ServerConnectionLost = 0x2,
    /// Game migration failed
    MigrationFailed = 0x3,
    GameDestroyed = 0x4,
    GameEnded = 0x5,
    /// Generic player left the game reason
    #[tdf(default)]
    #[default]
    PlayerLeft = 0x6,
    GroupLeft = 0x7,
    /// Player kicked
    PlayerKicked = 0x8,
    /// Player kicked and banned
    PlayerKickedWithBan = 0x9,
    /// Failed to join from the queue
    PlayerJoinFromQueueFailed = 0xA,
    PlayerReservationTimeout = 0xB,
    HostEjected = 0xC,
}

#[derive(TdfSerialize)]
pub struct AdminListChange {
    #[tdf(tag = "ALST")]
    pub player_id: UserId,
    #[tdf(tag = "GID")]
    pub game_id: GameId,
    #[tdf(tag = "OPER")]
    pub operation: AdminListOperation,
    #[tdf(tag = "UID")]
    pub host_id: UserId,
}

/// Different operations that can be performed on
/// the admin list
#[derive(Debug, Clone, Copy, TdfSerialize, TdfTyped)]
#[repr(u8)]
pub enum AdminListOperation {
    Add = 0,
    Remove = 1,
}

#[derive(TdfSerialize)]
pub struct PlayerStateChange {
    #[tdf(tag = "GID")]
    pub gid: GameId,
    #[tdf(tag = "PID")]
    pub pid: UserId,
    #[tdf(tag = "STAT")]
    pub state: PlayerState,
}

#[derive(TdfSerialize)]
pub struct JoinComplete {
    #[tdf(tag = "GID")]
    pub game_id: GameId,
    #[tdf(tag = "PID")]
    pub player_id: UserId,
}

#[derive(TdfSerialize)]
pub struct HostMigrateStart {
    #[tdf(tag = "GID")]
    pub game_id: GameId,
    #[tdf(tag = "HOST")]
    pub host_id: UserId,
    #[tdf(tag = "PMIG")]
    pub pmig: u32,
    #[tdf(tag = "SLOT")]
    pub slot: u8,
}

#[derive(TdfSerialize)]
pub struct HostMigrateFinished {
    #[tdf(tag = "GID")]
    pub game_id: GameId,
}

#[derive(
    Default, Debug, Serialize, Clone, Copy, PartialEq, Eq, TdfDeserialize, TdfSerialize, TdfTyped,
)]
#[repr(u8)]
pub enum PlayerState {
    /// Link between the mesh points is not connected
    #[default]
    #[tdf(default)]
    Reserved = 0x0,
    Queued = 0x1,
    /// Link is being formed between two mesh points
    ActiveConnecting = 0x2,
    ActiveMigrating = 0x3,
    /// Link is connected between two mesh points
    ActiveConnected = 0x4,
    ActiveKickPending = 0x5,
}

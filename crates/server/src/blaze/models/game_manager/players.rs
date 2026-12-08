use pocket_relay_desktop_services::models::{game_manager::GameId, users::UserId};
use serde::Serialize;
use tdf::{TdfDeserialize, TdfSerialize, TdfTyped};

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

#[derive(TdfDeserialize)]
pub struct AddAdminPlayerRequest {
    #[tdf(tag = "GID")]
    pub game_id: GameId,
    #[tdf(tag = "PID")]
    pub player_id: UserId,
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

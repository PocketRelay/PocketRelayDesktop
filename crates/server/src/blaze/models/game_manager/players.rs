use pocket_relay_desktop_services::models::{
    game_manager::GameId,
    users::{MinimalUserDto, UserId},
};
use serde::Serialize;
use tdf::{ObjectId, TdfDeserialize, TdfSerialize, TdfTyped};

use crate::blaze::{
    game_version::UNSPECIFIED_TEAM_INDEX,
    models::{
        game_manager::SlotType,
        util::{LOCALE_NZ, NetworkAddress},
    },
};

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

/// Message for a player joining notification
#[derive(TdfSerialize)]
pub struct PlayerJoining {
    #[tdf(tag = "GID")]
    pub game_id: GameId,
    #[tdf(tag = "PDAT")]
    pub player_data: GamePlayerData,
}

#[derive(TdfTyped)]
#[tdf(group)]
pub struct GamePlayerData {
    /// ID of the game
    pub game_id: GameId,
    /// Details of the user
    pub user: MinimalUserDto,
    /// Slot within the game assigned to the player
    pub slot: usize,
    /// Current state of the player
    pub state: PlayerState,
    /// Network address that can be used to reach the player
    pub network_address: NetworkAddress,
}

impl TdfSerialize for GamePlayerData {
    fn serialize<S: tdf::prelude::TdfSerializer>(&self, w: &mut S) {
        // Custom data
        w.tag_blob_empty(b"BLOB");
        // External ID
        w.tag_u8(b"EXID", 0);
        // Game ID
        w.tag_owned(b"GID", self.game_id);
        // Account locale
        w.tag_u32(b"LOC", LOCALE_NZ);
        // Player name
        w.tag_str(b"NAME", &self.user.username);
        // Player ID
        w.tag_owned(b"PID", self.user.id);
        // Player network data
        w.tag_ref(b"PNET", &self.network_address);
        // Slot ID
        w.tag_owned(b"SID", self.slot);
        // Slot type
        w.tag_alt(b"SLOT", SlotType::PublicParticipant);
        // Player state
        w.tag_ref(b"STAT", &self.state);
        // Team index
        w.tag_u16(b"TIDX", UNSPECIFIED_TEAM_INDEX);
        // Unix millisecond timestamp of the player joined the game in
        w.tag_u8(b"TIME", 0);
        // User group ID
        w.tag_alt(b"UGID", ObjectId::new_raw(0, 0, 0));
        // Player session ID
        w.tag_owned(b"UID", self.user.id);
        w.tag_group_end();
    }
}

/// Request to update the state of a mesh connection between
/// payers.
#[derive(TdfDeserialize)]
pub struct UpdateMeshRequest {
    #[tdf(tag = "GID")]
    pub game_id: GameId,
    #[tdf(tag = "TARG")]
    pub targets: Vec<PlayerConnectionStatus>,
}

#[derive(TdfDeserialize, TdfTyped)]
#[tdf(group)]
pub struct PlayerConnectionStatus {
    #[tdf(tag = "PID")]
    pub player_id: UserId,
    #[tdf(tag = "STAT")]
    pub status: PlayerNetConnectionStatus,
}

#[derive(TdfDeserialize, TdfTyped)]
#[repr(u8)]
pub enum PlayerNetConnectionStatus {
    Disconnected = 0x0,
    EstablishingConnection = 0x1,
    Connected = 0x2,
}

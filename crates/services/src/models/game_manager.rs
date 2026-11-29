use bitflags::bitflags;
use num_enum::{FromPrimitive, IntoPrimitive};
use serde::{Deserialize, Serialize};

pub type GameId = u64;

#[derive(
    Default, Debug, Clone, Copy, PartialEq, Eq, FromPrimitive, IntoPrimitive, Serialize, Deserialize,
)]
#[repr(u8)]
pub enum GameState {
    /// Data structure just created
    NewState = 0x0,
    /// Closed to joins/matchmaking
    #[default]
    Initializing = 0x1,
    /// Game will need topology host assigned when player joins.
    InactiveVirtual = 0x2,
    /// Game created via matchmaking is waiting for connections to be established and validated.
    ConnectionVerification = 0x3,
    /// Pre game state, obey joinMode flags
    PreGame = 0x82,
    /// Game available, obey joinMode flag
    InGame = 0x83,
    /// After game is done,closed to joins/matchmaking
    PostGame = 0x4,
    /// Game migration state, closed to joins/matchmaking
    Migrating = 0x5,
    /// Game destruction state, closed to joins/matchmaking
    Destructing = 0x6,
    /// Game resettable state, closed to joins/matchmaking, but available to be reset
    Resettable = 0x7,
    /// Unresponsive, closed to joins/matchmaking
    Unresponsive = 0x9,
    /// Initialized state, intended for the use of game group
    GameGroupInitialized = 0x10,
}

bitflags! {
    #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
    pub struct GameSettings: u16 {
        const NONE = 0;
        const OPEN_TO_BROWSING = 1;
        const OPEN_TO_MATCHMAKING = 2;
        const OPEN_TO_INVITES = 4;
        const OPEN_TO_JOIN_BY_PLAYER = 8;
        const HOST_MIGRATABLE = 0x10;
        const RANKED = 0x20;
        const ADMIN_ONLY_INVITES = 0x40;
        const ENFORCE_SINGLE_GROUP_JOIN = 0x80;
        const JOIN_IN_PROGRESS_SUPPORTED = 0x100;
        const ADMIN_INVITE_ONLY_IGNORE_ENTRY_CHECKS = 0x200;
        const IGNORE_ENTRY_CRITERIA_WITH_INVITE = 0x400;
        const ENABLE_PERSISTED_GAME_ID = 0x800;
        const ALLOW_SAME_TEAM_ID = 0x1000;
        const VIRTUALIZED = 0x2000;
        const SEND_ORPHANED_GAME_REPORT_EVENT = 0x4000;
        const ALLOW_ANY_REPUTATION = 0x8000;
    }
}

impl From<GameSettings> for u16 {
    fn from(value: GameSettings) -> Self {
        value.bits()
    }
}

impl From<u16> for GameSettings {
    fn from(value: u16) -> Self {
        GameSettings::from_bits_retain(value)
    }
}

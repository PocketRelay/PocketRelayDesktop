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

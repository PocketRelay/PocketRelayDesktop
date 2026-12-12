use pocket_relay_desktop_services::models::{game_manager::GameId, users::UserId};
use tdf::TdfSerialize;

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

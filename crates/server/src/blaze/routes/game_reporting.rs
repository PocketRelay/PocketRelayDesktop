use pocket_relay_desktop_blaze_networking::Packet;

use crate::blaze::{
    components::game_reporting, models::game_reporting::GameReportResponse, session::SessionLink,
};

pub async fn handle_submit_offline_game_report(session: SessionLink) {
    // TODO:
    // - Handle submission and gather N7 and challenge point data
    // - Push updated data to leaderboard service

    session.notify(Packet::notify(
        game_reporting::COMPONENT,
        game_reporting::GAME_REPORT_SUBMITTED,
        GameReportResponse,
    ));
}

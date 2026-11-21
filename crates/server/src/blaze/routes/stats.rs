use pocket_relay_desktop_blaze_networking::Blaze;

use crate::blaze::models::leaderboard::{
    EntityCountResponse, LeaderboardGroupRequest, LeaderboardGroupResponse, LeaderboardResponse,
};

pub async fn handle_get_leaderboard() -> Blaze<LeaderboardResponse> {
    // TODO: Real leaderboard
    Blaze(LeaderboardResponse {
        values: Default::default(),
    })
}

pub async fn handle_get_centered_leaderboard() -> Blaze<LeaderboardResponse> {
    // TODO: Real leaderboard
    Blaze(LeaderboardResponse {
        values: Default::default(),
    })
}
pub async fn handle_get_filtered_leaderboard() -> Blaze<LeaderboardResponse> {
    // TODO: Real leaderboard
    Blaze(LeaderboardResponse {
        values: Default::default(),
    })
}

pub async fn handle_get_leaderboard_entity_count() -> Blaze<EntityCountResponse> {
    let count = 0; // TODO: Real entity count

    Blaze(EntityCountResponse { count })
}

pub async fn handle_get_leaderboard_group(
    Blaze(req): Blaze<LeaderboardGroupRequest>,
) -> Option<Blaze<LeaderboardGroupResponse<'static>>> {
    let name = req.name;
    let is_n7 = name.starts_with("N7Rating");
    if !is_n7 && !name.starts_with("ChallengePoints") {
        return None;
    }
    let split = if is_n7 { 8 } else { 15 };
    let local_code = name.split_at(split).1.to_lowercase();
    let locale = get_locale_name(&local_code);
    let group = if is_n7 {
        let desc = format!("N7 Rating - {locale}");
        LeaderboardGroupResponse {
            name,
            desc,
            sname: "n7rating",
            sdsc: "N7 Rating",
            gname: "ME3LeaderboardGroup",
        }
    } else {
        let desc = format!("Challenge Points - {locale}");
        LeaderboardGroupResponse {
            name,
            desc,
            sname: "ChallengePoints",
            sdsc: "Challenge Points",
            gname: "ME3ChallengePoints",
        }
    };
    Some(Blaze(group))
}

fn get_locale_name(code: &str) -> &str {
    match code as &str {
        "global" => "Global",
        "de" => "Germany",
        "en" => "English",
        "es" => "Spain",
        "fr" => "France",
        "it" => "Italy",
        "ja" => "Japan",
        "pl" => "Poland",
        "ru" => "Russia",
        "nz" => "New Zealand",
        value => value,
    }
}

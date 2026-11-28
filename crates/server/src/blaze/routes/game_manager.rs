use std::sync::Arc;

use pocket_relay_desktop_blaze_networking::{Extension, ServerResult};
use pocket_relay_desktop_services::services::game_manager::GameManagerService;

pub async fn handle_join_game() {
    todo!("handle joining an existing game through another player (used by invite system only)")
}

pub async fn handle_get_game_data() {
    todo!("handle getting the game data for games by id (used by the invite system only)")
}

pub async fn handle_create_game(
    Extension(game_manager): Extension<Arc<dyn GameManagerService>>,
) -> ServerResult<()> {
    // game_manager.create_game();
    Ok(())
}
pub async fn handle_set_attributes(
    Extension(game_manager): Extension<Arc<dyn GameManagerService>>,
) -> ServerResult<()> {
    // game_manager.set_game_attributes(game_id, attributes);
    Ok(())
}

pub async fn handle_advance_game_state(
    Extension(game_manager): Extension<Arc<dyn GameManagerService>>,
) -> ServerResult<()> {
    // game_manager.set_game_state(game_id, state);
    Ok(())
}

pub async fn handle_set_game_settings(
    Extension(game_manager): Extension<Arc<dyn GameManagerService>>,
) -> ServerResult<()> {
    // game_manager.set_game_settings(game_id, settings);
    Ok(())
}

pub async fn handle_remove_player(
    Extension(game_manager): Extension<Arc<dyn GameManagerService>>,
) -> ServerResult<()> {
    // game_manager.remove_player(game_id, player_id)
    Ok(())
}

pub async fn handle_update_mesh_connection() {
    todo!("handle updating the mesh connection status")
}

pub async fn handle_add_admin_player(
    Extension(game_manager): Extension<Arc<dyn GameManagerService>>,
) -> ServerResult<()> {
    // game_manager.add_admin_player(game_id, player_id)
    Ok(())
}

pub async fn handle_start_matchmaking(
    Extension(game_manager): Extension<Arc<dyn GameManagerService>>,
) -> ServerResult<()> {
    // game_manager.begin_matchmaking();
    Ok(())
}
pub async fn handle_cancel_matchmaking(
    Extension(game_manager): Extension<Arc<dyn GameManagerService>>,
) -> ServerResult<()> {
    // game_manager.cancel_matchmaking();
    Ok(())
}

pub async fn handle_replay_game() {
    todo!("handle replaying a game (restart)")
}

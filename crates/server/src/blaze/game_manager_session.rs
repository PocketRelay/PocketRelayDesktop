use std::sync::Arc;

use pocket_relay_desktop_local_socket_tunnel::SocketTunnelPool;
use pocket_relay_desktop_services::services::game_manager::GameManagerEvent;
use tokio::sync::mpsc;

use crate::blaze::session::SessionLink;

pub async fn handle_game_manager_session(
    session: SessionLink,
    socket_tunnel_pool: Arc<SocketTunnelPool>,
    mut rx: mpsc::UnboundedReceiver<GameManagerEvent>,
) {
    while let Some(msg) = rx.recv().await {
        match msg {
            GameManagerEvent::GameSetup(game_setup_event) => {}
            GameManagerEvent::AddUserSub(add_user_sub_event) => todo!(),
            GameManagerEvent::PlayerJoining(player_joining_event) => todo!(),
            GameManagerEvent::PlayerStateChange => todo!(),
            GameManagerEvent::PlayerJoinComplete => todo!(),
            GameManagerEvent::AddAdminPlayer => todo!(),
            GameManagerEvent::PlayerRemoved => todo!(),
            GameManagerEvent::RemoveUserSub => todo!(),
            GameManagerEvent::AdminListChanged => todo!(),
            GameManagerEvent::GameReportingIdChange => todo!(),
            GameManagerEvent::GameStateChange(game_state_change_event) => todo!(),
            GameManagerEvent::GameSettingsChange(game_settings_change_event) => todo!(),
            GameManagerEvent::GameAttributesChange(game_attributes_change_event) => todo!(),
        }
    }
}

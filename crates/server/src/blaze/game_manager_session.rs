use std::sync::Arc;

use pocket_relay_desktop_local_socket_tunnel::SocketTunnelPool;
use pocket_relay_desktop_services::services::game_manager::GameManagerEvent;
use tokio::sync::mpsc;

use crate::blaze::session::SessionLink;

pub struct GameManagerSession {
    /// The underlying session handle for sending notification packets
    session: SessionLink,

    /// Access to the socket tunnel pool to access the known ports of
    /// the tunnel sockets for coordinating player connections
    socket_tunnel_pool: Arc<SocketTunnelPool>,

    /// Channel for events from the game manager
    rx: mpsc::UnboundedReceiver<GameManagerEvent>,
}

impl GameManagerSession {
    pub fn new(
        session: SessionLink,
        socket_tunnel_pool: Arc<SocketTunnelPool>,
        rx: mpsc::UnboundedReceiver<GameManagerEvent>,
    ) -> Self {
        Self {
            session,
            socket_tunnel_pool,
            rx,
        }
    }

    pub async fn start(mut self) {
        while let Some(msg) = self.rx.recv().await {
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
}

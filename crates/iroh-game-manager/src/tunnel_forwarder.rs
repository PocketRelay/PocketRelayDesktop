use std::sync::Arc;

use pocket_relay_desktop_local_socket_tunnel::SocketTunnelPoolOwner;

use crate::state::IrohGameManagerState;

pub async fn forward_tunnel_messages(
    state: Arc<IrohGameManagerState>,
    mut pool: SocketTunnelPoolOwner,
) {
    while let Some(message) = pool.receiver.recv().await {
        let game = state.game.read();
        let game = match game.as_ref() {
            Some(game) => game,
            None => continue,
        };

        if let Err(error) = game.forward_game_data_message(message.socket_id, message.message) {
            tracing::error!(?error, "failed to forward game data message");
        }
    }
}

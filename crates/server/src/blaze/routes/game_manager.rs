use std::{collections::HashMap, sync::Arc};

use pocket_relay_desktop_blaze_networking::{
    Blaze, BlazeError, Extension, GlobalError, ServerResult,
};
use pocket_relay_desktop_local_socket_tunnel::SocketTunnelPool;
use pocket_relay_desktop_services::services::{
    game_manager::{GameManagerEvent, GameManagerService},
    users::UsersService,
};
use tokio::sync::mpsc;

use crate::blaze::{
    models::game_manager::{
        AddAdminPlayerRequest, CreateGameRequest, CreateGameResponse, MatchmakingRequest,
        RemovePlayerRequest, SetAttributesRequest, SetSettingRequest, SetStateRequest,
    },
    session::SessionLink,
};

pub async fn handle_join_game() {
    todo!("handle joining an existing game through another player (used by invite system only)")
}

pub async fn handle_get_game_data() {
    todo!("handle getting the game data for games by id (used by the invite system only)")
}

pub async fn handle_create_game(
    session: SessionLink,
    Extension(socket_tunnel_pool): Extension<Arc<SocketTunnelPool>>,
    Extension(users_service): Extension<Arc<dyn UsersService>>,
    Extension(game_manager): Extension<Arc<dyn GameManagerService>>,
    Blaze(request): Blaze<CreateGameRequest>,
) -> ServerResult<Blaze<CreateGameResponse>> {
    let user = users_service.get_self_user().await.map_err(|error| {
        tracing::error!(?error, "failed to obtain self user");
        BlazeError::from(GlobalError::System)
    })?;

    let attributes: HashMap<String, String> = request.attributes.into_iter().collect();

    let game = game_manager
        .create_game(user, attributes, request.setting)
        .await
        .map_err(|error| {
            tracing::error!(?error, "failed to create game");
            BlazeError::from(GlobalError::System)
        })?;

    tokio::spawn(handle_game_manager_session(
        session,
        socket_tunnel_pool,
        game.events,
    ));

    Ok(Blaze(CreateGameResponse { game_id: 1 }))
}

async fn handle_game_manager_session(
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

pub async fn handle_set_attributes(
    Blaze(request): Blaze<SetAttributesRequest>,
    Extension(game_manager): Extension<Arc<dyn GameManagerService>>,
) -> ServerResult<()> {
    game_manager
        .set_game_attributes(request.game_id, request.attributes.into_iter().collect())
        .await
        .map_err(|error| {
            tracing::error!(?error, "failed to set game attributes");
            BlazeError::from(GlobalError::System)
        })?;
    Ok(())
}

pub async fn handle_advance_game_state(
    Extension(game_manager): Extension<Arc<dyn GameManagerService>>,
    Blaze(request): Blaze<SetStateRequest>,
) -> ServerResult<()> {
    game_manager
        .set_game_state(request.game_id, request.state)
        .await
        .map_err(|error| {
            tracing::error!(?error, "failed to set game state");
            BlazeError::from(GlobalError::System)
        })?;

    Ok(())
}

pub async fn handle_set_game_settings(
    Extension(game_manager): Extension<Arc<dyn GameManagerService>>,
    Blaze(request): Blaze<SetSettingRequest>,
) -> ServerResult<()> {
    game_manager
        .set_game_settings(request.game_id, request.setting)
        .await
        .map_err(|error| {
            tracing::error!(?error, "failed to set game settings");
            BlazeError::from(GlobalError::System)
        })?;
    Ok(())
}

pub async fn handle_remove_player(
    Extension(game_manager): Extension<Arc<dyn GameManagerService>>,
    Blaze(request): Blaze<RemovePlayerRequest>,
) -> ServerResult<()> {
    game_manager
        .remove_player(request.game_id, request.player_id)
        .await
        .map_err(|error| {
            tracing::error!(?error, "failed to cancel matchmaking");
            BlazeError::from(GlobalError::System)
        })?;

    Ok(())
}

pub async fn handle_update_mesh_connection() {
    // todo!("handle updating the mesh connection status")
}

pub async fn handle_add_admin_player(
    Extension(game_manager): Extension<Arc<dyn GameManagerService>>,
    Blaze(request): Blaze<AddAdminPlayerRequest>,
) -> ServerResult<()> {
    game_manager
        .add_admin_player(request.game_id, request.player_id)
        .await
        .map_err(|error| {
            tracing::error!(?error, "failed to cancel matchmaking");
            BlazeError::from(GlobalError::System)
        })?;

    Ok(())
}

pub async fn handle_start_matchmaking(
    session: SessionLink,
    Extension(socket_tunnel_pool): Extension<Arc<SocketTunnelPool>>,
    Extension(users_service): Extension<Arc<dyn UsersService>>,
    Extension(game_manager): Extension<Arc<dyn GameManagerService>>,
    Blaze(request): Blaze<MatchmakingRequest>,
) -> ServerResult<()> {
    let user = users_service.get_self_user().await.map_err(|error| {
        tracing::error!(?error, "failed to obtain self user");
        BlazeError::from(GlobalError::System)
    })?;

    let channel = game_manager
        .begin_matchmaking(user, request.rules)
        .await
        .map_err(|error| {
            tracing::error!(?error, "failed to cancel matchmaking");
            BlazeError::from(GlobalError::System)
        })?;

    tokio::spawn(handle_game_manager_session(
        session,
        socket_tunnel_pool,
        channel.events,
    ));

    Ok(())
}
pub async fn handle_cancel_matchmaking(
    Extension(game_manager): Extension<Arc<dyn GameManagerService>>,
) -> ServerResult<()> {
    game_manager.cancel_matchmaking().await.map_err(|error| {
        tracing::error!(?error, "failed to cancel matchmaking");
        BlazeError::from(GlobalError::System)
    })?;
    Ok(())
}

pub async fn handle_replay_game() {
    todo!("handle replaying a game (restart)")
}

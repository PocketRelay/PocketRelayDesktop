use std::{collections::HashMap, sync::Arc};

use pocket_relay_desktop_blaze_networking::{
    Blaze, BlazeError, Extension, GlobalError, Packet, ServerResult,
};
use pocket_relay_desktop_local_socket_tunnel::SocketTunnelPool;
use pocket_relay_desktop_services::services::{
    game_manager::GameManagerService, users::UsersService,
};

use crate::blaze::{
    components::game_manager,
    game_manager_session::GameManagerSession,
    models::game_manager::{
        AddAdminPlayerRequest, AsyncMatchmakingStatus, CreateGameRequest, CreateGameResponse,
        MatchmakingRequest, RemovePlayerRequest, SetAttributesRequest, SetSettingRequest,
        SetStateRequest,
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
        .create_game(user.clone(), attributes, request.setting)
        .await
        .map_err(|error| {
            tracing::error!(?error, "failed to create game");
            BlazeError::from(GlobalError::System)
        })?;

    let game_session = GameManagerSession::new(session, user, socket_tunnel_pool, game.events);
    tokio::spawn(game_session.start());

    Ok(Blaze(CreateGameResponse { game_id: 1 }))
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

    let user_id = user.id;

    let channel = game_manager
        .begin_matchmaking(user.clone(), request.rules)
        .await
        .map_err(|error| {
            tracing::error!(?error, "failed to cancel matchmaking");
            BlazeError::from(GlobalError::System)
        })?;

    // MUST be sent to players at least once when matchmaking otherwise it may fail
    session.notify(Packet::notify(
        game_manager::COMPONENT,
        game_manager::MATCHMAKING_ASYNC_STATUS,
        AsyncMatchmakingStatus { player_id: user_id },
    ));

    let game_session = GameManagerSession::new(session, user, socket_tunnel_pool, channel.events);
    tokio::spawn(game_session.start());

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

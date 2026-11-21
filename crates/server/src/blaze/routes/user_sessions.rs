use std::sync::Arc;

use pocket_relay_desktop_blaze_networking::{
    Blaze, BlazeError, Extension, GlobalError, ServerResult,
};
use pocket_relay_desktop_services::services::users::UsersService;

use crate::blaze::models::auth::SilentAuthResponse;

pub async fn handle_lookup_user() {
    // TODO: We don't really need this, its only for invites which we
    // don't need to support yet
    todo!()
}

pub async fn handle_resume_session(
    Extension(users_service): Extension<Arc<dyn UsersService>>,
) -> ServerResult<Blaze<SilentAuthResponse>> {
    // TODO: Real session resumptions
    let user = users_service.get_self_user().await.map_err(|error| {
        tracing::error!(?error, "failed to obtain self user");
        BlazeError::from(GlobalError::System)
    })?;

    Ok(Blaze(SilentAuthResponse {
        session_token: "dummy-session".to_string(),
        user,
    }))
}

pub async fn handle_update_network_info() {
    // Ignored, we don't use this
}

pub async fn handle_update_hardware_flags() {
    // Ignored, we don't use this
}

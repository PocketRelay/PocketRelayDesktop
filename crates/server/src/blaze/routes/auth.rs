use std::{borrow::Cow, sync::Arc};

use pocket_relay_desktop_blaze_networking::{
    Blaze, BlazeError, Extension, GlobalError, error::AuthenticationError,
};
use pocket_relay_desktop_services::services::users::UsersService;

use crate::blaze::{
    models::auth::{
        AuthResponse, BlazeEntitlement, GetAuthTokenResponse, LegalContent, LegalDocsInfo,
        ListEntitlements2Request, ListEntitlements2Response, PersonaResponse, SilentAuthResponse,
    },
    resources::entitlements::ENTITLEMENTS,
};

pub async fn handle_login(
    Extension(users_service): Extension<Arc<dyn UsersService>>,
) -> Result<Blaze<AuthResponse>, BlazeError> {
    let user = users_service.get_self_user().await.map_err(|error| {
        tracing::error!(?error, "failed to obtain self user");
        BlazeError::from(GlobalError::System)
    })?;

    Ok(Blaze(AuthResponse {
        session_token: "dummy-session".to_string(),
        user,
    }))
}

pub async fn handle_silent_login(
    Extension(users_service): Extension<Arc<dyn UsersService>>,
) -> Result<Blaze<SilentAuthResponse>, BlazeError> {
    let user = users_service.get_self_user().await.map_err(|error| {
        tracing::error!(?error, "failed to obtain self user");
        BlazeError::from(GlobalError::System)
    })?;

    // return Err(BlazeError::from(AuthenticationError::InvalidSessionKey));

    Ok(Blaze(SilentAuthResponse {
        session_token: "dummy-session".to_string(),
        user,
    }))
}

pub async fn handle_origin_login(
    Extension(users_service): Extension<Arc<dyn UsersService>>,
) -> Result<Blaze<SilentAuthResponse>, BlazeError> {
    let user = users_service.get_self_user().await.map_err(|error| {
        tracing::error!(?error, "failed to obtain self user");
        BlazeError::from(GlobalError::System)
    })?;

    Ok(Blaze(SilentAuthResponse {
        session_token: "dummy-session".to_string(),
        user,
    }))
}

pub async fn handle_logout() {
    // TODO: Logout if actually required
}

pub async fn handle_list_user_entitlements_2(
    Blaze(ListEntitlements2Request { tag }): Blaze<ListEntitlements2Request>,
) -> Option<Blaze<ListEntitlements2Response>> {
    if !tag.is_empty() {
        return None;
    }

    let list = ENTITLEMENTS.iter().map(BlazeEntitlement::from).collect();
    Some(Blaze(ListEntitlements2Response { list }))
}

pub async fn handle_login_persona(
    Extension(users_service): Extension<Arc<dyn UsersService>>,
) -> Result<Blaze<PersonaResponse>, BlazeError> {
    let user = users_service.get_self_user().await.map_err(|error| {
        tracing::error!(?error, "failed to obtain self user");
        BlazeError::from(GlobalError::System)
    })?;

    Ok(Blaze(PersonaResponse { user }))
}

pub async fn handle_forgot_password() {
    // TODO: Handle forgot password (probably not required)
}

pub async fn handle_create_account() {
    // TODO: Account creation, currently ignored
}

pub async fn handle_get_legal_docs_info() -> Blaze<LegalDocsInfo> {
    Blaze(LegalDocsInfo)
}

pub async fn handle_get_terms_of_service_content() -> Blaze<LegalContent> {
    // TODO: Source actual TOS content from remote server or local file
    Blaze(LegalContent {
        col: 0xdaed,
        content: Cow::Borrowed("<h1>This is a terms of service placeholder</h1>"),
        path: "webterms/au/en/pc/default/09082020/02042022",
    })
}

pub async fn handle_get_privacy_policy_content() -> Blaze<LegalContent> {
    // TODO: Source actual privacy policy content from remote server or local file
    Blaze(LegalContent {
        col: 0xc99c,
        content: Cow::Borrowed("<h1>This is a privacy policy placeholder</h1>"),
        path: "webprivacy/au/en/pc/default/08202020/02042022",
    })
}

pub async fn handle_get_auth_token() -> Blaze<GetAuthTokenResponse> {
    // TODO: Issue authentication token for GAW access for currently authenticated user
    Blaze(GetAuthTokenResponse {
        // Currently a mock implementation
        token: "test".to_string(),
    })
}

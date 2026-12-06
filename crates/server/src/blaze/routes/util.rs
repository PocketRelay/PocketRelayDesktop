use std::{
    cmp::Ordering,
    sync::Arc,
    time::{Duration, SystemTime, UNIX_EPOCH},
};

use pocket_relay_desktop_blaze_networking::{
    Blaze, BlazeError, Extension, GlobalError, Packet, ServerResult,
};
use pocket_relay_desktop_services::services::users::UsersService;
use tdf::prelude::TdfMap;

use crate::blaze::{
    components::user_sessions,
    models::util::{
        FetchConfigRequest, FetchConfigResponse, NotifyUserAdded, NotifyUserUpdated, PingResponse,
        PostAuthResponse, PreAuthResponse, SetClientMetricsRequest, SettingsResponse,
        SettingsSaveRequest, SuspendPingRequest, TelemetryServer, TickerServer, UserDataFlags,
        UserIdentification, UserSessionExtendedData, UtilError,
    },
    resources::client_config::fetch_client_config,
    session::SessionLink,
};

pub async fn handle_get_telemetry_server() -> Blaze<TelemetryServer> {
    Blaze(TelemetryServer)
}

pub async fn handle_get_ticker_server() -> Blaze<TickerServer> {
    Blaze(TickerServer)
}

pub async fn handle_pre_auth() -> ServerResult<Blaze<PreAuthResponse>> {
    Ok(Blaze(PreAuthResponse))
}

pub async fn handle_post_auth(
    session: SessionLink,
    Extension(users_service): Extension<Arc<dyn UsersService>>,
) -> ServerResult<Blaze<PostAuthResponse>> {
    // TODO: Need to trigger a self subscription
    let user = users_service.get_self_user().await.map_err(|error| {
        tracing::error!(?error, "failed to obtain self user");
        BlazeError::from(GlobalError::System)
    })?;

    let target_id = user.id;

    // Notify the addition of this user data to the subscriber
    session.notify(Packet::notify(
        user_sessions::COMPONENT,
        user_sessions::USER_ADDED,
        NotifyUserAdded {
            session_data: UserSessionExtendedData { game: None },
            user: UserIdentification::from_player(&user),
        },
    ));

    // Notify the user that they are now subscribed to this user
    session.notify(Packet::notify(
        user_sessions::COMPONENT,
        user_sessions::USER_UPDATED,
        NotifyUserUpdated {
            flags: UserDataFlags::SUBSCRIBED | UserDataFlags::ONLINE,
            player_id: target_id,
        },
    ));

    Ok(Blaze(PostAuthResponse {
        telemetry: TelemetryServer,
        ticker: TickerServer,
        user_id: user.id,
    }))
}

pub async fn handle_ping(session: SessionLink) -> Blaze<PingResponse> {
    session.data.set_alive();
    let server_time = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or(Duration::ZERO)
        .as_secs();
    Blaze(PingResponse { server_time })
}

pub async fn handle_fetch_client_config(
    Blaze(FetchConfigRequest { id }): Blaze<FetchConfigRequest>,
) -> ServerResult<Blaze<FetchConfigResponse>> {
    let config = fetch_client_config(&id).await.map_err(|error| {
        tracing::error!(?error, %id, "failed to fetch client config");
        BlazeError::from(GlobalError::System)
    })?;

    Ok(Blaze(FetchConfigResponse { config }))
}

pub async fn handle_suspend_user_ping(
    session: SessionLink,
    Blaze(SuspendPingRequest { time_value }): Blaze<SuspendPingRequest>,
) -> BlazeError {
    let res = match time_value.cmp(&90000000) {
        Ordering::Less => UtilError::SuspendPingTimeTooSmall,
        Ordering::Greater => UtilError::SuspendPingTimeTooLarge,
        Ordering::Equal => {
            session
                .data
                .set_keep_alive_grace(Duration::from_micros(time_value as u64));

            UtilError::PingSuspended
        }
    };
    res.into()
}

pub async fn handle_user_settings_save(
    Extension(users_service): Extension<Arc<dyn UsersService>>,
    Blaze(SettingsSaveRequest { key, value }): Blaze<SettingsSaveRequest>,
) -> ServerResult<()> {
    users_service
        .set_user_data(&key, &value)
        .await
        .map_err(|error| {
            tracing::error!(?error, "failed to set user data");
            BlazeError::from(GlobalError::System)
        })?;

    Ok(())
}

pub async fn handle_user_settings_load_all(
    Extension(users_service): Extension<Arc<dyn UsersService>>,
) -> ServerResult<Blaze<SettingsResponse>> {
    let user_data = users_service.get_user_data().await.map_err(|error| {
        tracing::error!(?error, "failed to load user data");
        BlazeError::from(GlobalError::System)
    })?;

    let settings: TdfMap<String, String> = user_data.into_iter().collect();
    Ok(Blaze(SettingsResponse { settings }))
}

pub async fn handle_set_client_metrics(
    Blaze(SetClientMetricsRequest { .. }): Blaze<SetClientMetricsRequest>,
) {
    // We don't really care about anything here
}

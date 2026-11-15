use std::sync::Arc;

use pocket_relay_desktop_blaze_networking::{Blaze, BlazeError, Extension, GlobalError, Packet};
use pocket_relay_desktop_services::services::users::UsersService;

use crate::blaze::{
    components::messaging,
    models::messaging::{FetchMessageResponse, MessageNotify},
    session::SessionLink,
};

pub async fn handle_fetch_messages(
    session: SessionLink,
    Extension(users_service): Extension<Arc<dyn UsersService>>,
) -> Result<Blaze<FetchMessageResponse>, BlazeError> {
    // TODO: Proper messaging retrieval logic
    let user = users_service.get_self_user().await.map_err(|error| {
        tracing::error!(?error, "failed to obtain self user");
        BlazeError::from(GlobalError::System)
    })?;

    let menu_message =
        "<font color='#B2B2B2'>Pocket Relay Desktop</font> - <font color='#FFFF66'>Logged as: {n}</font>"
            .to_string();

    let mut message: String = menu_message.replace("{n}", &user.username);

    // Line terminator for the end of the message
    message.push(char::from(0x0A));

    let notify = Packet::notify(
        messaging::COMPONENT,
        messaging::SEND_MESSAGE,
        MessageNotify {
            message,
            player_id: user.id,
        },
    );

    session.notify(notify);
    Ok(Blaze(FetchMessageResponse { count: 1 }))
}

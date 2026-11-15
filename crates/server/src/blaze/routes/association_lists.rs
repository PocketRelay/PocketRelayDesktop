use pocket_relay_desktop_blaze_networking::Blaze;

use crate::blaze::models::association_lists::AssocListResponse;

pub async fn handle_get_lists() -> Blaze<AssocListResponse> {
    Blaze(AssocListResponse)
}

use pocket_relay_desktop_services::models::users::UserId;
use tdf::{Blob, GroupSlice, TdfDeserializeOwned, TdfSerialize, TdfType};

/// Structure of the request for starting matchmaking. Contains
/// the rule set that games must match in order to join
pub struct MatchmakingRequest {
    /// The matchmaking rule set
    pub rules: Vec<(String, String)>,
}

impl TdfDeserializeOwned for MatchmakingRequest {
    fn deserialize_owned(r: &mut tdf::TdfDeserializer<'_>) -> tdf::DecodeResult<Self> {
        r.until_tag(b"CRIT", TdfType::Group)?;
        let rule_count: usize = r.until_list_typed(b"RLST", TdfType::Group)?;

        let mut rules: Vec<(String, String)> = Vec::with_capacity(rule_count);
        for _ in 0..rule_count {
            let name: String = r.tag(b"NAME")?;
            let values_count: usize = r.until_list_typed(b"VALU", TdfType::String)?;
            if values_count < 1 {
                continue;
            }
            let value: String = String::deserialize_owned(r)?;
            if values_count > 1 {
                for _ in 1..rule_count {
                    Blob::skip(r)?;
                }
            }
            GroupSlice::deserialize_content_skip(r)?;
            rules.push((name, value));
        }

        Ok(Self { rules })
    }
}

/// Structure of the matchmaking response. This just contains
/// what normally would be a unique matchmaking ID but in this case
/// its just the session ID.
#[derive(TdfSerialize)]
pub struct MatchmakingResponse {
    /// The current session ID
    #[tdf(tag = "MSID")]
    pub id: UserId,
}

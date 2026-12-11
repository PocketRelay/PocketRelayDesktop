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

pub struct AsyncMatchmakingStatus {
    pub player_id: UserId,
}

impl TdfSerialize for AsyncMatchmakingStatus {
    fn serialize<S: tdf::TdfSerializer>(&self, w: &mut S) {
        w.tag_list_start(b"ASIL", TdfType::Group, 1);
        w.group_body(|w| {
            // Create game status
            w.group(b"CGS", |w| {
                // Evaluate status
                // PlayerCountSufficient = 1,
                // AcceptableHostFound = 2,
                // TeamSizesSufficient = 4
                w.tag_u8(b"EVST", 2 | 4);
                // Number of matchmaking sessions
                w.tag_u8(b"MMSN", 1);
                // Number of matched players
                w.tag_u8(b"NOMP", 0);
            });

            // Custom async status
            w.tag_group_empty(b"CUST");

            // DNF rule status
            w.group(b"DNFS", |w| {
                // My DNF value
                w.tag_zero(b"MDNF");
                // Max DNF value
                w.tag_zero(b"XDNF");
            });

            // Find game status
            w.group(b"FGS", |w| {
                // Number of games
                w.tag_zero(b"GNUM");
            });

            // Geo location rule status
            w.group(b"GEOS", |w| {
                // Max distance
                w.tag_zero(b"DIST");
            });

            // Generic rule status dictionary (TODO: RULES HERE)
            w.tag_map_start(b"GRDA", TdfType::String, TdfType::Group, 0);

            // Game size rule status
            w.group(b"GSRD", |w| {
                // Max player count accepted
                w.tag_u8(b"PMAX", 4);
                // Min player count accepted
                w.tag_u8(b"PMIN", 2);
            });

            // Host balance rule status
            w.group(b"HBRD", |w| {
                // Host balance values
                // HOSTS_STRICTLY_BALANCED = 0,
                // HOSTS_BALANCED = 1,
                // HOSTS_UNBALANCED = 2,

                w.tag_u8(b"BVAL", 1);
            });

            // Host viability rule status
            w.group(b"HVRD", |w| {
                // Host viability values
                // CONNECTION_ASSURED = 0,
                // CONNECTION_LIKELY = 1,
                // CONNECTION_FEASIBLE = 2,
                // CONNECTION_UNLIKELY = 3,

                w.tag_zero(b"VVAL");
            });

            // Ping site rule status
            w.group(b"PSRS", |_| {});

            // Rank rule status
            w.group(b"RRDA", |w| {
                // Matched rank flags
                w.tag_zero(b"RVAL");
            });

            // Team size rule status
            w.group(b"TSRS", |w| {
                // Max team size accepted
                w.tag_zero(b"TMAX");
                // Min team size accepted
                w.tag_zero(b"TMIN");
            });

            // UED rule status
            w.tag_map_empty(b"GRDA", TdfType::String, TdfType::Group);
            // Virtual game rule status
            w.group(b"VGRS", |w| w.tag_zero(b"VVAL"));
        });

        w.tag_owned(b"MSID", self.player_id);
        w.tag_owned(b"USID", self.player_id);
    }
}

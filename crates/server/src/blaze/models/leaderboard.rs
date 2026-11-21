use pocket_relay_desktop_services::models::users::UserId;
use serde::Deserialize;
use tdf::{TdfDeserialize, TdfSerialize, TdfType, TdfTyped};

use crate::blaze::components::user_sessions::PLAYER_TYPE;

/// Type of leaderboard entity
#[derive(Debug, Hash, Clone, Copy, PartialEq, Eq, Deserialize)]
#[repr(i32)]
pub enum LeaderboardType {
    /// Leaderboard based on the player N7 ratings
    N7Rating = 0,
    /// Leaderboard based on the player challenge point number
    ChallengePoints = 1,
}

impl From<&str> for LeaderboardType {
    fn from(value: &str) -> Self {
        if value.starts_with("N7Rating") {
            Self::N7Rating
        } else {
            Self::ChallengePoints
        }
    }
}

/// Structure for the request to retrieve the entity count
/// of a leaderboard
#[derive(TdfDeserialize)]
pub struct EntityCountRequest {
    /// The leaderboard name
    #[tdf(tag = "NAME", into = &str)]
    pub name: LeaderboardType,
}

/// Structure for the entity count response for finding the
/// number of entities in a leaderboard section
#[derive(TdfSerialize)]
pub struct EntityCountResponse {
    /// The number of entities in the leaderboard
    #[tdf(tag = "CNT")]
    pub count: usize,
}

pub struct LeaderboardResponse {
    pub values: Vec<LeaderboardDataAndRank>,
}

impl TdfSerialize for LeaderboardResponse {
    fn serialize<S: tdf::TdfSerializer>(&self, w: &mut S) {
        w.tag_list_slice(b"LDLS", &self.values);
    }
}

impl TdfSerialize for LeaderboardDataAndRank {
    fn serialize<S: tdf::TdfSerializer>(&self, w: &mut S) {
        w.group_body(|w| {
            w.tag_str(b"ENAM", &self.user_name);
            w.tag_u64(b"ENID", self.user_id);
            w.tag_u64(b"RANK", self.rank as u64);

            let value_str = self.value.to_string();
            w.tag_str(b"RSTA", &value_str);
            w.tag_zero(b"RWFG");
            w.tag_union_unset(b"RWST");

            w.tag_list_slice(b"STAT", &[value_str]);

            w.tag_zero(b"UATT");
        });
    }
}

impl TdfTyped for LeaderboardDataAndRank {
    const TYPE: TdfType = TdfType::Group;
}

#[derive(Debug)]
pub struct LeaderboardDataAndRank {
    /// Unique Identifier for the entry
    #[allow(unused)]
    pub id: u32,
    /// ID of the player this data is for
    pub user_id: UserId,
    /// The name of the player this entry is for
    pub user_name: String,
    /// The value of this leaderboard data
    ///
    /// Due to integer sizing from SeaORM and to fit the actual full complete u32 value set we have to
    /// treat this value as an i64 even though the value set is only ever within the bounds of u32:
    ///
    /// mismatched types; Rust type `i32` (as SQL type `INT4`) is not compatible with SQL type `INT8`
    pub value: i64,
    /// The ranking of this entry (Position in the leaderboard)
    pub rank: i64,
}

/// Structure for a request for a leaderboard group
#[derive(TdfDeserialize)]
pub struct LeaderboardGroupRequest {
    /// The name of the leaderboard group
    #[tdf(tag = "NAME")]
    pub name: String,
}

/// Structure for a leaderboard group response.
pub struct LeaderboardGroupResponse<'a> {
    pub name: String,
    pub desc: String,
    pub sname: &'a str,
    pub sdsc: &'a str,
    pub gname: &'a str,
}

impl TdfSerialize for LeaderboardGroupResponse<'_> {
    fn serialize<S: tdf::TdfSerializer>(&self, w: &mut S) {
        w.tag_u8(b"ACSD", 0);
        w.tag_str(b"BNAM", &self.name);
        w.tag_str(b"DESC", &self.desc);
        w.tag_alt(b"ETYP", PLAYER_TYPE);

        {
            w.tag_map_start(b"KSUM", TdfType::String, TdfType::Group, 1);
            "accountcountry".serialize(w);
            w.group_body(|w| {
                w.tag_map_tuples(b"KSVL", &[(0u8, 0u8)]);
            });
        }
        w.tag_u32(b"LBSZ", 0x7270e0);
        {
            w.tag_list_start(b"LIST", TdfType::Group, 1);
            w.group_body(|w| {
                w.tag_str(b"CATG", "MassEffectStats");
                w.tag_str(b"DFLT", "0");
                w.tag_u8(b"DRVD", 0x0);
                w.tag_str(b"FRMT", "%d");
                w.tag_str(b"KIND", "");
                w.tag_str(b"LDSC", self.sdsc);
                w.tag_str(b"META", "W=200, HMC=tableColHeader3, REMC=tableRowEntry3");
                w.tag_str(b"NAME", self.sname);
                w.tag_str(b"SDSC", self.sdsc);
                w.tag_u8(b"TYPE", 0x0);
            });
        }
        w.tag_str(b"META", "RF=@W=150, HMC=tableColHeader1, REMC=tableRowEntry1@ UF=@W=670, HMC=tableColHeader2, REMC=tableRowEntry2@");
        w.tag_str(b"NAME", self.gname);
        w.tag_str(b"SNAM", self.sname);
    }
}

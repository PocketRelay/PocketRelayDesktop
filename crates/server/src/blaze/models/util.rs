use std::{borrow::Cow, net::Ipv4Addr, sync::Arc};

use bitflags::bitflags;
use pocket_relay_desktop_blaze_networking::BlazeError;
use pocket_relay_desktop_services::models::{
    game_manager::GameId,
    users::{MinimalUserDto, UserDto, UserId},
};
use serde::Serialize;
use tdf::{ObjectId, TdfDeserialize, TdfDeserializeOwned, TdfMap, TdfSerialize, TdfType, TdfTyped};

use crate::blaze::{components::game_manager::GAME_TYPE, session_data::KEEP_ALIVE_DELAY};

/// Possibly regions that the telemetry server is disabled for?
pub const TELEMETRY_DISA: &str = "AD,AF,AG,AI,AL,AM,AN,AO,AQ,AR,AS,AW,AX,AZ,BA,BB,BD,BF,BH,BI,BJ,BM,BN,BO,BR,BS,BT,BV,BW,BY,BZ,CC,CD,CF,CG,CI,CK,CL,CM,CN,CO,CR,CU,CV,CX,DJ,DM,DO,DZ,EC,EG,EH,ER,ET,FJ,FK,FM,FO,GA,GD,GE,GF,GG,GH,GI,GL,GM,GN,GP,GQ,GS,GT,GU,GW,GY,HM,HN,HT,ID,IL,IM,IN,IO,IQ,IR,IS,JE,JM,JO,KE,KG,KH,KI,KM,KN,KP,KR,KW,KY,KZ,LA,LB,LC,LI,LK,LR,LS,LY,MA,MC,MD,ME,MG,MH,ML,MM,MN,MO,MP,MQ,MR,MS,MU,MV,MW,MY,MZ,NA,NC,NE,NF,NG,NI,NP,NR,NU,OM,PA,PE,PF,PG,PH,PK,PM,PN,PS,PW,PY,QA,RE,RS,RW,SA,SB,SC,SD,SG,SH,SJ,SL,SM,SN,SO,SR,ST,SV,SY,SZ,TC,TD,TF,TG,TH,TJ,TK,TL,TM,TN,TO,TT,TV,TZ,UA,UG,UM,UY,UZ,VA,VC,VE,VG,VN,VU,WF,WS,YE,YT,ZM,ZW,ZZ";
/// Bytes for the telemetry server key
const TELEMETRY_KEY: &[u8] = &[
    0x5E, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20,
    0xCE, 0xA4, 0x20, 0xDE, 0x8A, 0x20, 0x20, 0xDC, 0xB0, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20,
    0x20, 0xE4, 0xB1, 0x99, 0x20, 0xC7, 0x8E, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20,
    0x20, 0xC2, 0x89, 0x20, 0xC3, 0xAC, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20,
    0x20, 0x20, 0xCC, 0x89, 0x20, 0x20, 0xCC, 0x9A, 0x20, 0xC8, 0x99, 0x20, 0x20, 0xD8, 0x97, 0x20,
    0x20, 0xCD, 0x9B, 0x20, 0xCC, 0x99, 0x20, 0x20, 0x20, 0x20, 0xEB, 0xB2, 0xA6, 0x20, 0x20, 0x20,
    0x20, 0xC4, 0xA1, 0x20, 0xC6, 0x8C, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0xCB, 0xB2, 0xEE,
    0x88, 0x95, 0xD2, 0x80, 0x20,
];

/// The constant port for the ticker server
pub const TICKER_PORT: u16 = 8999;
/// The constant port for the telemetry server
pub const TELEMETRY_PORT: u16 = 42129;
// The constant port for the local http server
pub const LOCAL_HTTP_PORT: u16 = 42131;

// English locale NZ
pub const LOCALE_NZ: u32 = u32::from_be_bytes(*b"enNZ");

/// Unique identifier key for the ticker server
/// PLAYER_ID,TICKER_IP:TICKER_PORT,GAME_NAME,....Other values unknown
const TICKER_KEY: &str = "1,10.23.15.2:8999,masseffect-3-pc,10,50,50,50,50,0,12";

/// Origin auth source?
pub const AUTH_SOURCE: &str = "303107";
pub const BLAZE_VERSION: &str = "Blaze 3.15.08.0 (CL# 1905397)\n";

/// Alias used for ping sites
pub const PING_SITE_ALIAS: &str = "ea-sjc";

#[derive(Debug, Clone)]
#[repr(u16)]
#[allow(unused)]
pub enum UtilError {
    SuspendPingTimeTooLarge = 0x12c,
    SuspendPingTimeTooSmall = 0x12d,
    PingSuspended = 0x12e,
}

impl From<UtilError> for BlazeError {
    fn from(value: UtilError) -> Self {
        BlazeError(value as u16)
    }
}

/// Structure for the response to a ping request
#[derive(TdfSerialize)]
pub struct PingResponse {
    /// The number of seconds elapsed since the Unix Epoc
    #[tdf(tag = "STIM")]
    pub server_time: u64,
}

/// Structure for encoding the telemetry server details
pub struct TelemetryServer;

impl TdfSerialize for TelemetryServer {
    fn serialize<S: tdf::TdfSerializer>(&self, w: &mut S) {
        w.group(b"TELE", |w| {
            // Last known telemetry addresses: 159.153.235.32, gostelemetry.blaze3.ea.com
            w.tag_str(b"ADRS", "127.0.0.1");
            w.tag_zero(b"ANON");
            w.tag_str(b"DISA", TELEMETRY_DISA);
            w.tag_str(b"FILT", "-UION/****");
            // Encoded locale actually BE encoded string bytes (enNZ)
            w.tag_u32(b"LOC", LOCALE_NZ);
            w.tag_str(b"NOOK", "US,CA,MX");
            // Last known telemetry port: 9988
            w.tag_owned(b"PORT", TELEMETRY_PORT);
            w.tag_u16(b"SDLY", 15000);
            w.tag_str(b"SESS", "pcwdjtOCVpD");
            let key: Cow<str> = String::from_utf8_lossy(TELEMETRY_KEY);

            w.tag_str(b"SKEY", &key);
            w.tag_u8(b"SPCT", 75);
            w.tag_str_empty(b"STIM");
        });
    }
}

/// Structure for encoding the ticker server details
pub struct TickerServer;

impl TdfSerialize for TickerServer {
    fn serialize<S: tdf::TdfSerializer>(&self, w: &mut S) {
        w.group(b"TICK", |writer| {
            // Last known ticker addresses: 10.23.15.2, 10.10.78.150
            writer.tag_str(b"ADRS", "127.0.0.1");
            // Last known ticker port: 8999
            writer.tag_u16(b"PORT", TICKER_PORT);
            writer.tag_str(b"SKEY", TICKER_KEY);
        });
    }
}

/// Structure for the response to a pre authentication request
pub struct PreAuthResponse;

impl TdfSerialize for PreAuthResponse {
    fn serialize<S: tdf::TdfSerializer>(&self, w: &mut S) {
        w.tag_zero(b"ANON");
        // Authentication source
        w.tag_str(b"ASRC", AUTH_SOURCE);
        // List of components configured on the server.
        w.tag_list_slice(
            b"CIDS",
            &[
                0x1, 0x19, 0x4, 0x1c, 0x7, 0x9, 0xf802, 0x7800, 0xf, 0x7801, 0x7802, 0x7803,
                0x7805, 0x7806, 0x7d0,
            ],
        );
        w.tag_str_empty(b"CNGN");

        let ping_period = format!("{}s", KEEP_ALIVE_DELAY.as_secs());

        // Client configuration provided by the server
        w.group(b"CONF", |w| {
            w.tag_map_tuples(
                b"CONF",
                &[
                    // Client to server ping period
                    ("pingPeriod", ping_period.as_str()),
                    // VOIP headset update rate
                    ("voipHeadsetUpdateRate", "1000"),
                    // XLSP (Xbox Live Server Platform)
                    ("xlspConnectionIdleTimeout", "300"),
                ],
            );
        });

        // Service name.
        w.tag_str(b"INST", "masseffect-3-pc");
        // Underage support
        w.tag_bool(b"MINR", false);
        // Persona namespace
        w.tag_str(b"NASP", "cem_ea_id");
        // Title-specific identifier for legal documents retrieval
        w.tag_str_empty(b"PILD");
        // Server platform.
        w.tag_str(b"PLAT", "pc");

        w.tag_str_empty(b"PTAG");

        // Quality Of Service Server details
        w.group(b"QOSS", |w| {
            let (http_host, http_port) = ("0", 0);

            // (qtyp=2)
            w.group(b"BWPS", |w| {
                w.tag_str(b"PSA", http_host);
                w.tag_u16(b"PSP", http_port);
                w.tag_str(b"SNA", "prod-sjc");
            });

            // Number of probes to send to BWPS
            w.tag_u8(b"LNP", 1);

            // List of other Quality Of Service servers? Values present in this
            // list are later included in a ping list
            w.tag_map_empty(b"LTPS", TdfType::String, TdfType::Group);

            // Possibly server version ID (1161889797)
            w.tag_u32(b"SVID", 0x45410805);
        });

        // Registration source
        w.tag_str(b"RSRC", AUTH_SOURCE);
        // Server version.
        w.tag_str(b"SVER", BLAZE_VERSION)
    }
}

/// Structure for the response to a post authentication request
pub struct PostAuthResponse {
    /// The telemetry server details
    pub telemetry: TelemetryServer,
    /// The ticker server details
    pub ticker: TickerServer,
    /// The player ID of the player who this is for
    pub user_id: UserId,
}

impl TdfSerialize for PostAuthResponse {
    fn serialize<S: tdf::TdfSerializer>(&self, w: &mut S) {
        // Player Sync Service server details
        w.group(b"PSS", |w| {
            w.tag_str(b"ADRS", "playersyncservice.ea.com");
            w.tag_blob_empty(b"CSIG");
            w.tag_str(b"PJID", AUTH_SOURCE);
            w.tag_u16(b"PORT", 443);
            // Purchases (1) | FriendsList (2) | Achievements (4) | Consumables (8) = 0xF
            w.tag_u8(b"RPRT", 0xF);
            w.tag_u8(b"TIID", 0);
        });

        // Ticker & Telemetry server options
        self.telemetry.serialize(w);
        self.ticker.serialize(w);

        // User options
        w.group(b"UROP", |w| {
            w.tag_u8(b"TMOP", 1);
            w.tag_u64(b"UID", self.user_id);
        });
    }
}

/// Structure for the request to fetch a specific config
#[derive(TdfDeserialize)]
pub struct FetchConfigRequest {
    /// The ID for the config
    #[tdf(tag = "CFID")]
    pub id: String,
}

/// Structure for the response to fetching a config
#[derive(TdfSerialize)]
pub struct FetchConfigResponse {
    /// The configuration map
    #[tdf(tag = "CONF")]
    pub config: TdfMap<String, String>,
}

/// Structure for the suspend user ping request
#[derive(TdfDeserialize)]
pub struct SuspendPingRequest {
    /// The suspend ping value (Suspend time in microseconds)
    #[tdf(tag = "TVAL")]
    pub time_value: u32,
}

/// Structure for the request to update the settings for
/// the current player
#[derive(TdfDeserialize)]
pub struct SettingsSaveRequest {
    /// The new value for the key
    #[tdf(tag = "DATA")]
    pub value: String,
    /// The key to update
    #[tdf(tag = "KEY")]
    pub key: String,
}

/// Structure for the response to loading all the settings
#[derive(TdfDeserialize, TdfSerialize)]
pub struct SettingsResponse {
    /// The settings map
    #[tdf(tag = "SMAP")]
    pub settings: TdfMap<String, String>,
}

bitflags! {
    #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
    pub struct UpnpFlags: u16 {
        /// NAT type promoted from Moderate to Open due to UPnP success result.
        const NAT_PROMOTED = 0x1;
        /// WAN IP address does not match IP address seen by Blaze server.
        const DOUBLE_NAT = 0x2;
        /// External port derived by QoS was overridden by UPnP external port.
        const PORT_OVERRIDE = 0x4;
    }
}

impl From<u16> for UpnpFlags {
    fn from(value: u16) -> Self {
        Self::from_bits_retain(value)
    }
}

#[derive(Default, Debug, Clone, Copy, TdfDeserialize, TdfTyped)]
#[repr(u8)]
pub enum UpnpStatus {
    /// Upnp status unknown.
    #[default]
    #[tdf(default)]
    Unknown = 0,
    /// Upnp found, but not fully working.
    Found = 1,
    /// Upnp is enabled (found and port mapping added).
    Enabled = 2,
}

/// Contains UPnP data such as status flags, device info, etc.
#[derive(TdfDeserialize)]
pub struct SetClientMetricsRequest {
    /// pnp Blaze status flags.
    #[tdf(tag = "UBFL", into = u16)]
    pub blaze_flags: UpnpFlags,

    /// Upnp device info.
    #[tdf(tag = "UDEV")]
    pub device_info: String,

    /// Upnp status flags.
    #[tdf(tag = "UFLG")]
    pub flags: u16,

    /// Upnp last result code.
    #[tdf(tag = "ULRC")]
    #[allow(unused)]
    pub last_result_code: i32,

    /// Upnp metrics report NAT type.
    #[tdf(tag = "UNAT")]
    pub nat_type: u16,

    /// Upnp status.
    #[tdf(tag = "USTA")]
    pub status: UpnpStatus,

    /// WAN IP address
    #[tdf(tag = "UWAN", into = u32)]
    pub wan: Ipv4Addr,
}

#[derive(TdfTyped)]
#[tdf(group)]
pub struct UserSessionExtendedData {
    /// Networking data for the session
    // pub net: Arc<NetData>,
    /// ID of the game the player is in (if present)
    pub game: Option<GameId>,
}

impl TdfSerialize for UserSessionExtendedData {
    fn serialize<S: tdf::TdfSerializer>(&self, w: &mut S) {
        const DMAP_LEADERBOARD_N7_RATING: u32 = 0x70001;
        // TODO: Maybe actually load this value
        const DMAP_LEADERBOARD_N7_RATING_VALUE: u32 = 100;

        w.group_body(|w| {
            // Network address
            w.tag_ref(b"ADDR", &NetworkAddress::Default);
            // Best ping site alias
            w.tag_str(b"BPS", PING_SITE_ALIAS);
            // Country
            w.tag_str_empty(b"CTY");
            // Client data
            w.tag_var_int_list_empty(b"CVAR");
            // Data map (Custom player data integer keyed)
            w.tag_map_tuples(
                b"DMAP",
                &[
                    // The players n7 rating
                    (DMAP_LEADERBOARD_N7_RATING, DMAP_LEADERBOARD_N7_RATING_VALUE),
                ],
            );
            // Hardware flags
            // w.tag_owned(b"HWFG", self.net.hardware_flags.bits());
            w.tag_owned(b"HWFG", 0);
            // Ping server latency list
            // w.tag_list_slice(b"PSLM", &self.net.ping_site_latency);
            w.tag_list_empty(b"PSLM", TdfType::VarInt);
            // Quality of service data
            // w.tag_ref(b"QDAT", &self.net.qos);
            w.tag_ref(b"QDAT", &QosNetworkData::default());
            // User info attributes
            w.tag_owned(b"UATT", 0u8);

            if let Some(game) = self.game {
                // Blaze object ID list
                w.tag_list_slice(b"ULST", &[ObjectId::new(GAME_TYPE, game as u64)]);
            }
        });
    }
}

/// Structure for storing extended network data
#[derive(Debug, Copy, Clone, Default, Serialize, TdfSerialize, TdfDeserialize, TdfTyped)]
#[tdf(group)]
pub struct QosNetworkData {
    /// The client's downstream network bandwidth (in bits per second).
    #[tdf(tag = "DBPS")]
    pub dbps: u32,
    /// The client's network address translation type (aka firewall/router type).
    #[tdf(tag = "NATT")]
    pub natt: NatType,
    /// The client's upstream network bandwidth (in bits per second).
    #[tdf(tag = "UBPS")]
    pub ubps: u32,
}

//
#[derive(Debug, Default, Copy, Clone, Serialize, TdfDeserialize, TdfSerialize, TdfTyped)]
#[repr(u8)]
pub enum NatType {
    /// Players behind an open NAT can usually connect to any other player and are ideal game hosts.
    Open = 0x0,
    /// Players behind a moderate NAT can usually connect to other open or moderate players.
    Moderate = 0x1,
    /// Players behind a strict (but sequential) NAT can usually only connect to open players and are poor game hosts.
    StrictSequential = 0x2,
    /// Players behind a strict (non-sequential) NAT can usually only connect to open players and are the worst game hosts.
    Strict = 0x3,
    /// unknown NAT type; possibly timed out trying to detect NAT.
    #[default]
    #[tdf(default)]
    Unknown = 0x4,
}

#[derive(Default, Debug, Clone, TdfSerialize, TdfDeserialize, TdfTyped, Serialize)]
#[serde(untagged)]
pub enum NetworkAddress {
    #[tdf(key = 0x2, tag = "VALU")]
    AddressPair(IpPairAddress),
    #[tdf(unset)]
    Unset,
    #[default]
    #[tdf(default)]
    Default,
    // XboxClient = 0x0,
    // XboxServer = 0x1,
    // Pair = 0x2,
    // IpAddress = 0x3,
    // HostnameAddress = 0x4,
}

/// Type alias for ports which are always u16
pub type Port = u16;

/// Pair of socket addresses
#[derive(Debug, Default, Clone, TdfDeserialize, TdfSerialize, TdfTyped, Serialize)]
#[tdf(group)]
pub struct IpPairAddress {
    #[tdf(tag = "EXIP")]
    pub external: BlazeSocketAddrV4,
    #[tdf(tag = "INIP")]
    pub internal: BlazeSocketAddrV4,
}

/// IPv4 + port address pair
#[derive(Debug, Clone, Copy, TdfDeserialize, TdfSerialize, TdfTyped, Serialize)]
#[tdf(group)]
pub struct BlazeSocketAddrV4 {
    #[tdf(tag = "IP", into = u32)]
    #[serde(rename = "address")]
    pub addr: Ipv4Addr,
    #[tdf(tag = "PORT")]
    pub port: u16,
}

impl Default for BlazeSocketAddrV4 {
    fn default() -> Self {
        Self {
            addr: Ipv4Addr::UNSPECIFIED,
            port: 0,
        }
    }
}

#[derive(TdfTyped)]
#[tdf(group)]
pub struct UserIdentification<'a> {
    pub id: UserId,
    pub name: &'a str,
}

impl<'a> UserIdentification<'a> {
    pub fn from_player(player: &'a MinimalUserDto) -> Self {
        Self {
            id: player.id,
            name: &player.username,
        }
    }

    pub fn from_user(player: &'a UserDto) -> Self {
        Self {
            id: player.id,
            name: &player.username,
        }
    }
}

impl TdfSerialize for UserIdentification<'_> {
    fn serialize<S: tdf::TdfSerializer>(&self, w: &mut S) {
        w.group_body(|w| {
            // Account ID
            w.tag_owned(b"AID", self.id);
            // Account locale
            w.tag_owned(b"ALOC", 0x64654445u32);
            // External blob
            w.tag_blob_empty(b"EXBB");
            // External ID
            w.tag_zero(b"EXID");
            // Blaze ID
            w.tag_owned(b"ID", self.id);
            // Account name
            w.tag_str(b"NAME", self.name);
        });
    }
}

bitflags! {
    #[derive(Default, Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize)]
    pub struct UserDataFlags: u8 {
        const NONE = 0;
        const SUBSCRIBED = 1;
        const ONLINE = 2;
    }
}

impl From<UserDataFlags> for u8 {
    fn from(value: UserDataFlags) -> Self {
        value.bits()
    }
}

impl From<u8> for UserDataFlags {
    fn from(value: u8) -> Self {
        UserDataFlags::from_bits_retain(value)
    }
}

#[derive(TdfSerialize)]
pub struct NotifyUserAdded<'a> {
    /// The user session data
    #[tdf(tag = "DATA")]
    pub session_data: UserSessionExtendedData,
    /// The added user identification
    #[tdf(tag = "USER")]
    pub user: UserIdentification<'a>,
}

#[derive(TdfSerialize)]
pub struct NotifyUserRemoved {
    /// The ID of the removed user
    #[tdf(tag = "BUID")]
    pub player_id: UserId,
}

#[derive(TdfSerialize)]
pub struct NotifyUserUpdated {
    #[tdf(tag = "FLGS", into = u8)]
    pub flags: UserDataFlags,
    /// The ID of the updated user
    #[tdf(tag = "ID")]
    pub player_id: UserId,
}

#[derive(TdfSerialize)]
pub struct UserSessionExtendedDataUpdate {
    #[tdf(tag = "DATA")]
    pub data: UserSessionExtendedData,
    #[tdf(tag = "USID")]
    pub user_id: UserId,
}

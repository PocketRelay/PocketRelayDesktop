use tdf::TdfMap;

use crate::blaze::models::util::{LOCAL_HTTP_PORT, TELEMETRY_DISA, TELEMETRY_PORT};

/// Creates a map for the data configuration ME3_DATA client configuration
/// this configuration includes the addresses for the the Galaxy At War
/// server (GAW_SERVER_BASE_URL) and shop image contents (IMG_MNGR_BASE_URL)
/// these urls are set to (gosredirector.ea.com) because the client will
/// redirect this host and handle the request proxy itself
///
///
/// Last known original server values:
///
/// Galaxy At War: https://wal.tools.gos.ea.com/wal/masseffect-gaw-pc
/// Image Server: http://eaassets-a.akamaihd.net/gameplayservices/prod/MassEffect/3/
/// Telemetry Server: 159.153.235.32:9988
///
pub fn data_config() -> TdfMap<String, String> {
    let prefix = format!("http://127.0.0.1:{LOCAL_HTTP_PORT}");

    let tele_port = TELEMETRY_PORT;

    let mut config = TdfMap::with_capacity(15);
    config.insert("GAW_SERVER_BASE_URL".to_string(), format!("{prefix}/"));
    config.insert(
        "IMG_MNGR_BASE_URL".to_string(),
        format!("{prefix}/content/"),
    );
    config.insert("IMG_MNGR_MAX_BYTES".to_string(), "1048576".to_string());
    config.insert("IMG_MNGR_MAX_IMAGES".to_string(), "5".to_string());
    config.insert("JOB_THROTTLE_0".to_string(), "10000".to_string());
    config.insert("JOB_THROTTLE_1".to_string(), "5000".to_string());
    config.insert("JOB_THROTTLE_2".to_string(), "1000".to_string());
    config.insert("MATCH_MAKING_RULES_VERSION".to_string(), "5".to_string());
    config.insert("MULTIPLAYER_PROTOCOL_VERSION".to_string(), "3".to_string());
    config.insert("TEL_DISABLE".to_string(), TELEMETRY_DISA.to_string());
    config.insert(
        "TEL_DOMAIN".to_string(),
        "pc/masseffect-3-pc-anon".to_string(),
    );
    config.insert("TEL_FILTER".to_string(), "-UION/****".to_string());
    config.insert("TEL_PORT".to_string(), tele_port.to_string());
    config.insert("TEL_SEND_DELAY".to_string(), "15000".to_string());
    config.insert("TEL_SEND_PCT".to_string(), "75".to_string());
    config.insert("TEL_SERVER".to_string(), "127.0.0.1".to_string());
    config
}

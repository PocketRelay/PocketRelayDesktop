use tdf::TdfMap;

use base64ct::{Base64, Encoding};

pub mod coalesced;
pub mod data_config;
pub mod entitlements;
pub mod messages;
pub mod talk_file;

/// Type of a base64 chunks map
pub type ChunkMap = TdfMap<String, String>;

const ME3_DIME: &str = include_str!("../data/dime.xml");

pub async fn fetch_client_config(id: &str) -> anyhow::Result<TdfMap<String, String>> {
    Ok(match id {
        "ME3_DATA" => data_config::data_config(),
        "ME3_MSG" => messages::messages(),
        "ME3_ENT" => entitlements::load_entitlements(),
        "ME3_DIME" => {
            let mut map = TdfMap::with_capacity(1);
            map.insert("Config".to_string(), ME3_DIME.to_string());
            map
        }
        "ME3_BINI_VERSION" => {
            let mut map = TdfMap::with_capacity(2);
            map.insert("SECTION".to_string(), "BINI_PC_COMPRESSED".to_string());
            map.insert("VERSION".to_string(), "40128".to_string());
            map
        }
        "ME3_BINI_PC_COMPRESSED" => match coalesced::create_coalesced_map().await {
            Ok(map) => map,
            Err(err) => {
                tracing::error!("Failed to load server coalesced: {err}");
                anyhow::bail!("failed to load server coalesced")
            }
        },
        id => {
            if let Some(lang) = id.strip_prefix("ME3_LIVE_TLK_PC_") {
                talk_file::talk_file(lang).await
            } else {
                TdfMap::default()
            }
        }
    })
}

/// Converts to provided slice of bytes into an ordered TdfMap where
/// the keys are the chunk index and the values are the bytes encoded
/// as base64 chunks. The map contains a CHUNK_SIZE key which states
/// how large each chunk is and a DATA_SIZE key indicating the total
/// length of the chunked value
pub fn create_base64_map(bytes: &[u8]) -> ChunkMap {
    // The size of the chunks
    const CHUNK_LENGTH: usize = 255;

    let encoded: String = Base64::encode_string(bytes);
    let length = encoded.len();
    let mut output: ChunkMap = TdfMap::with_capacity((length / CHUNK_LENGTH) + 2);

    let mut index = 0;
    let mut offset = 0;

    while offset < length {
        let o1 = offset;
        offset += CHUNK_LENGTH;

        let slice = if offset < length {
            &encoded[o1..offset]
        } else {
            &encoded[o1..]
        };

        output.insert(format!("CHUNK_{index}"), slice.to_string());
        index += 1;
    }

    output.insert("CHUNK_SIZE".to_string(), CHUNK_LENGTH.to_string());
    output.insert("DATA_SIZE".to_string(), length.to_string());
    output
}

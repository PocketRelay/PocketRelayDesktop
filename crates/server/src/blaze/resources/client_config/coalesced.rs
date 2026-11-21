use std::{io::Write, path::Path};

use me3_coalesced_parser::{Coalesced, serialize_coalesced};

use crate::blaze::resources::client_config::{ChunkMap, create_base64_map};

use flate2::{Compression, write::ZlibEncoder};

/// Embedded default coalesced
static DEFAULT_COALESCED: &[u8] = include_bytes!("../data/coalesced.json");

/// Loads the local coalesced if one is present falling back
/// to the default one on error or if its missing
pub async fn create_coalesced_map() -> std::io::Result<ChunkMap> {
    // Load the coalesced from JSON
    let coalesced = load_coalesced().await;

    // Serialize the coalesced to bytes
    let serialized = serialize_coalesced(&coalesced);

    // Encode and compress the coalesced
    generate_coalesced(&serialized)
}

/// Loads the fallback coalesced from the embedded bytes
pub fn fallback_coalesced_file() -> Coalesced {
    serde_json::from_slice(DEFAULT_COALESCED)
        // Game cannot run without a proper coalesced
        .expect("Server fallback coalesced is malformed")
}

/// Attempts to load the local coalesced file from the data folder
pub async fn local_coalesced_file() -> std::io::Result<Coalesced> {
    let local_path = Path::new("data/coalesced.json");
    let bytes = tokio::fs::read(local_path).await?;

    match serde_json::from_slice(&bytes) {
        Ok(value) => Ok(value),
        Err(err) => {
            tracing::error!("Failed to parse server coalesced: {err}");

            Err(std::io::Error::other("Failed to parse server coalesced"))
        }
    }
}

async fn load_coalesced() -> Coalesced {
    match local_coalesced_file().await {
        Ok(result) => result,
        Err(err) => {
            // Log errors if the file existed
            if !matches!(err.kind(), std::io::ErrorKind::NotFound) {
                tracing::error!(
                    "Unable to load local coalesced file falling back to default: {err}"
                );
            }

            // Fallback to default
            fallback_coalesced_file()
        }
    }
}

/// Generates a compressed coalesced from the provided bytes
pub fn generate_coalesced(bytes: &[u8]) -> std::io::Result<ChunkMap> {
    let compressed: Vec<u8> = {
        let mut encoder = ZlibEncoder::new(Vec::new(), Compression::new(6));
        encoder.write_all(bytes)?;
        encoder.finish()?
    };

    let mut encoded = Vec::with_capacity(16 + compressed.len());
    encoded.extend_from_slice(b"NIBC");
    encoded.extend_from_slice(&1u32.to_le_bytes());
    encoded.extend_from_slice(&(compressed.len() as u32).to_le_bytes());
    encoded.extend_from_slice(&(bytes.len() as u32).to_le_bytes());
    encoded.extend_from_slice(&compressed);
    Ok(create_base64_map(&encoded))
}

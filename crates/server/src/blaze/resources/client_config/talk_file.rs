use std::{borrow::Cow, path::Path};

use embeddy::Embedded;

use crate::blaze::resources::client_config::{ChunkMap, create_base64_map};

/// Embedded copy of the default known talk files
#[derive(Embedded)]
#[folder = "src/blaze/resources/data/tlk"]
struct DefaultTlkFiles;

/// Attempts to load a talk file from a local file
pub async fn local_talk_file(lang: &str) -> std::io::Result<Vec<u8>> {
    let file_name = format!("{lang}.tlk");
    let local_path = format!("data/{file_name}");
    let local_path = Path::new(&local_path);
    tokio::fs::read(local_path).await
}

/// Loads a fallback talk file from the embedded talk files list
/// using the specified language. Will fallback to default if the
/// language is not found.
pub fn fallback_talk_file(lang: &str) -> &'static [u8] {
    let file_name = format!("{lang}.tlk");

    // Fallback to embedded tlk files
    DefaultTlkFiles::get(&file_name)
        // Fallback to default tlk
        .unwrap_or_else(|| {
            DefaultTlkFiles::get("default.tlk").expect("Server missing default embedded tlk file")
        })
}

/// Retrieves a talk file for the specified language code falling back
/// to the `ME3_TLK_DEFAULT` default talk file if it could not be found
///
/// `lang` The talk file language
pub async fn talk_file(lang: &str) -> ChunkMap {
    let bytes: Cow<'static, [u8]> = match local_talk_file(lang).await {
        Ok(result) => Cow::Owned(result),
        Err(err) => {
            // Log errors if the file existed
            if !matches!(err.kind(), std::io::ErrorKind::NotFound) {
                tracing::error!("Unable to load local talk file falling back to default: {err}");
            }

            // Fallback to default
            Cow::Borrowed(fallback_talk_file(lang))
        }
    };

    create_base64_map(&bytes)
}

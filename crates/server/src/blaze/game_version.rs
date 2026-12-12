/// Constant for the maximum number of players allowed in
/// a game at one time. Used to determine a games full state
pub const MAX_PLAYERS: usize = 4;

pub const GAME_PROTOCOL_VERSION: &str = "ME3-295976325-179181965240128";

/// UNSPECIFIED_TEAM_INDEX will assign the player to whichever team has room.
pub const UNSPECIFIED_TEAM_INDEX: u16 = 0xffff;

/// Computed hash of the game version
pub const GAME_PROTOCOL_VERSION_HASH: u64 = compute_version_hash(GAME_PROTOCOL_VERSION);

/// Game version hashing
///
/// Credits to Aim4kill https://github.com/PocketRelay/Server/issues/59
const fn compute_version_hash(version: &str) -> u64 {
    const OFFSET: u64 = 2166136261;
    const PRIME: u64 = 16777619;

    let version_bytes = version.as_bytes();

    let mut hash = OFFSET;
    let mut i = 0;

    while i < version_bytes.len() {
        hash = (hash.wrapping_mul(PRIME)) ^ (version_bytes[i] as u64);
        i += 1;
    }

    hash
}

#[cfg(test)]
mod test {
    use super::compute_version_hash;

    /// Ensure the version hashing algorithm produces the correct result
    #[test]
    fn test_compute_version_hash() {
        let input: &str = "ME3-295976325-179181965240128";
        let expected: u64 = 0x5a4f2b378b715c6;
        let output: u64 = compute_version_hash(input);
        assert_eq!(output, expected);
    }
}

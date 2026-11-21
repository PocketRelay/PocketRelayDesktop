use tdf::TdfMap;

const DEFAULT_ENTITLEMENTS: &str = include_str!("../data/entitlements.dmap");

pub fn load_entitlements() -> TdfMap<String, String> {
    load_entitlements_str(DEFAULT_ENTITLEMENTS)
}

fn load_entitlements_str(entitlements: &str) -> TdfMap<String, String> {
    let vec = entitlements
        .lines()
        .filter_map(|line| line.split_once('='))
        .map(|(key, value)| (key.to_string(), value.to_string()))
        .collect();
    TdfMap::from_presorted_elements(vec)
}

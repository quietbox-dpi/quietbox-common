/// Read by `core_engine::sites` in quietbox-core.
pub const SITES: &str = include_str!("../sites.toml");

#[test]
fn every_entry_is_a_domain_listed_once() {
    let t: toml::Table = SITES.parse().unwrap();
    let text = |v: &toml::Value| v.as_str().unwrap().to_string();
    let sites: Vec<String> = t["category"].as_array().unwrap().iter().flat_map(|c| c["sites"].as_array().unwrap()).map(text).collect();
    let hosts = t["hosts"].as_table().unwrap();
    let all: Vec<String> = sites.iter().cloned().chain(hosts.values().flat_map(|h| h.as_array().unwrap()).map(text)).collect();
    for d in &all {
        assert!(d.contains('.') && d.bytes().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || b".-".contains(&c)), "{d}");
        assert_eq!(all.iter().filter(|x| *x == d).count(), 1, "{d} is listed twice");
    }
    assert!(hosts.keys().all(|h| sites.contains(h)));
}

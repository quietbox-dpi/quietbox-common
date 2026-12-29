//! What the quietbox apps share: the configuration, stored as TOML, and the sites the setup tests.
//! Where the file lives is up to the app.
#![forbid(unsafe_code)]

use core_engine::config::Profile;
use core_engine::net::UdpCheck;
use serde::{Deserialize, Serialize};
use std::{collections::HashSet, io, path::Path};

/// Holds the sites the user adds.
pub const CUSTOM: &str = "Custom sites";

/// Safe-for-work sites blocked in Turkey, according to EngelliWeb: https://ifade.org.tr/kacgundur/?lang=tr
const BUILT_IN: [(&str, &[&str]); 6] = [
    ("Gaming & Community", &["discord.com", "roblox.com", "wattpad.com", "arkadium.com", "imvu.com"]),
    ("Developer, Links & Hosting", &["pastebin.com", "rentry.co", "pages.dev", "bitly.com", "cutt.ly", "beacons.ai", "bento.me"]),
    ("eSIM Stores", &["airalo.com", "holafly.com", "saily.com", "esim.io"]),
    ("Radio, Audio & Media", &["tunein.com", "radio.garden", "iheart.com", "shoutcast.com", "laut.fm", "issuu.com", "smashwords.com"]),
    ("Sports & Tickets", &["onefootball.com", "si.com", "nbcsports.com", "talksport.com", "viagogo.com"]),
    ("News & Reference", &["amerikaninsesi.com", "wikileaks.org"]),
];

/// What an app needs besides its main site: a strategy that only opens `roblox.com` still leaves games without
/// assets. Not in the config, so that changes reach existing users.
const RELATED: [(&str, &[&str]); 3] = [
    ("arkadium.com", &["www.arkadium.com", "arenacloud.cdn.arkadiumhosted.com", "eagle-user-api-prod.arkadiumhosted.com"]),
    ("discord.com", &["gateway.discord.gg", "cdn.discordapp.com", "media.discordapp.net", "images-ext-1.discordapp.net", "updates.discord.com"]),
    ("roblox.com", &[
        "www.roblox.com", "apis.roblox.com", "gamejoin.roblox.com", "clientsettingscdn.roblox.com", "assetdelivery.roblox.com",
        "setup.rbxcdn.com", "tr.rbxcdn.com", "c0.rbxcdn.com",
    ]),
];

/// Discord's IP discovery request, with which a call starts and which DPI looks for.
const DISCOVERY: [u8; 74] = {
    let mut d = [0; 74];
    (d[1], d[3], d[7]) = (1, 70, 1);
    d
};

// shortcut: fixed addresses, as neither has a DNS name; one that answers is enough. Replace them when they retire, or
// read Discord's from https://latency.discord.media/rtc
const UDP: [UdpCheck; 2] = [
    // voice servers
    UdpCheck {
        site: "discord.com",
        servers: &[([104, 29, 154, 106], 19302), ([104, 29, 146, 89], 19302), ([104, 29, 148, 30], 19302), ([104, 29, 148, 108], 19302)],
        request: &DISCOVERY,
        answer: &[0, 2, 0, 70],
    },
    // the network the game servers are in: a STUN binding request
    UdpCheck {
        site: "roblox.com",
        servers: &[([128, 116, 21, 67], 3478), ([128, 116, 44, 71], 3478), ([128, 116, 13, 66], 3478), ([128, 116, 50, 92], 3478)],
        request: b"\x00\x01\x00\x00\x21\x12\xA4\x42quietbox-dpi",
        answer: &[1, 1],
    },
];

pub fn udp_checks(sites: &[String]) -> impl Iterator<Item = &'static UdpCheck> {
    const { &UDP }.iter().filter(|c| sites.iter().any(|s| s == c.site))
}

/// `site`, then the other hosts its app needs.
fn hosts_of(site: &str) -> impl Iterator<Item = &str> {
    let related = RELATED.iter().find(|r| r.0 == site).map_or(&[][..], |r| r.1);
    std::iter::once(site).chain(related.iter().copied())
}

/// The hosts to find a strategy for.
pub fn scan_hosts(sites: &[String]) -> Vec<String> {
    let mut seen = HashSet::new();
    sites.iter().flat_map(|s| hosts_of(s)).filter(|h| seen.insert(*h)).map(String::from).collect()
}

/// Turns the results of `scan_hosts` into one per site: that of its worst host, for which `rank` is highest.
pub fn by_site<S: Copy>(sites: &[String], hosts: &[(String, S)], rank: impl Fn(S) -> u8) -> Vec<(String, S)> {
    let worst = |s: &String| hosts_of(s).filter_map(|h| hosts.iter().find(|r| r.0 == h)).map(|r| r.1).max_by_key(|r| rank(*r));
    sites.iter().filter_map(|s| Some((s.clone(), worst(s)?))).collect()
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Probe {
    pub domain: String,
    pub enabled: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Category {
    pub name: String,
    /// Off means none of its sites is tested; they keep their own setting.
    pub enabled: bool,
    #[serde(default)]
    pub probes: Vec<Probe>,
}

impl Category {
    /// The domains to test.
    pub fn active(&self) -> impl Iterator<Item = &String> {
        self.probes.iter().filter(|p| self.enabled && p.enabled).map(|p| &p.domain)
    }
}

fn default_categories() -> Vec<Category> {
    BUILT_IN.iter().chain(&[(CUSTOM, &[][..])]).map(|(name, domains)| Category {
        name: name.to_string(),
        enabled: true,
        probes: domains.iter().map(|d| Probe { domain: d.to_string(), enabled: true }).collect(),
    }).collect()
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Config {
    /// The background service follows this.
    pub enabled: bool,
    /// `https://host/path`, `tls://host` or a plain IP address.
    pub dns_server: String,
    pub dns_custom: Vec<String>,
    /// A blocked site that the last setup opened, for checking whether the bypass works.
    pub health_site: String,
    /// TTL of the decoys before UDP traffic, as found by the setup.
    pub udp_ttl: u8,
    pub accent: String,
    pub active: String,
    pub categories: Vec<Category>,
    pub profiles: Vec<Profile>,
}

impl Default for Config {
    fn default() -> Self {
        Config {
            enabled: false,
            dns_server: "https://1.1.1.1/dns-query".into(),
            dns_custom: vec![],
            health_site: String::new(),
            udp_ttl: 5,
            accent: "#9BD48A".into(),
            active: String::new(),
            categories: default_categories(),
            profiles: vec![],
        }
    }
}

impl Config {
    /// A missing file gives the defaults; a broken one is an error so it is not overwritten.
    pub fn load(path: &Path) -> io::Result<Self> {
        match std::fs::read_to_string(path) {
            Ok(s) => toml::from_str(&s).map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e.message().to_string())),
            Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(Self::default()),
            Err(e) => Err(e),
        }
    }

    pub fn save(&self, path: &Path) -> io::Result<()> {
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir)?;
        }
        let tmp = path.with_extension("toml.tmp");
        std::fs::write(&tmp, toml::to_string_pretty(self).map_err(io::Error::other)?)?;
        std::fs::rename(tmp, path)
    }

    /// The sites to test, as listed. Compare DNS servers with these, not with their `scan_hosts`: hosts of one
    /// site share addresses, which looks like a poisoned answer.
    pub fn probe_domains(&self) -> Vec<String> {
        self.categories.iter().flat_map(Category::active).cloned().collect()
    }

    /// Adds a custom site. False if it is listed already.
    pub fn add_probe(&mut self, domain: String) -> bool {
        if self.categories.iter().flat_map(|c| &c.probes).any(|p| p.domain == domain) {
            return false;
        }
        let i = self.categories.iter().position(|c| c.name == CUSTOM).unwrap_or_else(|| {
            self.categories.push(Category { name: CUSTOM.into(), enabled: true, probes: vec![] });
            self.categories.len() - 1
        });
        self.categories[i].probes.push(Probe { domain, enabled: true });
        true
    }

    pub fn remove_probe(&mut self, domain: &str) {
        for c in self.categories.iter_mut().filter(|c| c.name == CUSTOM) {
            c.probes.retain(|p| p.domain != domain);
        }
    }

    pub fn toggle_category(&mut self, index: usize) {
        if let Some(c) = self.categories.get_mut(index) {
            c.enabled = !c.enabled;
        }
    }

    pub fn toggle_probe(&mut self, domain: &str) {
        if let Some(p) = self.categories.iter_mut().flat_map(|c| &mut c.probes).find(|p| p.domain == domain) {
            p.enabled = !p.enabled;
        }
    }

    pub fn active_profile(&self) -> Option<&Profile> {
        self.profiles.iter().find(|p| p.name == self.active)
    }
}

/// Accepts `Example.com`, `https://example.com/path` or `*.example.com`.
pub fn clean_domain(s: &str) -> Option<String> {
    let s = s.trim().to_ascii_lowercase();
    let s = s.split_once("://").map_or(&*s, |x| x.1).split(['/', ':']).next()?.trim_start_matches("*.").trim_matches('.');
    let ok = s.contains('.') && s.len() <= 253 && s.bytes().all(|c| c.is_ascii_alphanumeric() || matches!(c, b'-' | b'.' | b'_'));
    ok.then(|| s.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trip() {
        let p = Profile { name: "a".into(), strategy: "--split-pos=2".parse().unwrap(), domains: vec!["discord.com".into()] };
        let c = Config { active: "a".into(), profiles: vec![p], ..Default::default() };
        let path = std::env::temp_dir().join(format!("quietbox-test-{}/c.toml", std::process::id()));
        c.save(&path).unwrap();
        assert_eq!(Config::load(&path).unwrap(), c);
        std::fs::write(&path, "enabled = 5").unwrap();
        assert!(Config::load(&path).is_err());
        std::fs::remove_dir_all(path.parent().unwrap()).unwrap();
        assert_eq!(clean_domain(" https://*.Itch.io/x").unwrap(), "itch.io");
        assert!(clean_domain("a b.com").is_none() && clean_domain("localhost").is_none());
    }

    #[test]
    fn scans_what_the_apps_need() {
        let mut c = Config::default();
        assert!(RELATED.iter().all(|r| c.probe_domains().iter().any(|d| d == r.0) && r.1.iter().all(|h| clean_domain(h).as_deref() == Some(*h))));
        assert_eq!(scan_hosts(&c.probe_domains())[..2], ["discord.com", "gateway.discord.gg"]);
        assert_eq!(scan_hosts(&c.probe_domains()).len(), 30 + 16);
        c.add_probe("cdn.discordapp.com".into()); // already covered
        assert_eq!(scan_hosts(&c.probe_domains()).len(), 30 + 16);
        c.toggle_probe("roblox.com");
        assert!(!scan_hosts(&c.probe_domains()).iter().any(|d| d.contains("roblox") || d.contains("rbxcdn")));
    }

    #[test]
    fn udp_checks_follow_the_sites() {
        let sites = |s: &[String]| udp_checks(s).map(|c| c.site).collect::<Vec<_>>();
        assert_eq!(sites(&Config::default().probe_domains()), ["discord.com", "roblox.com"]);
        assert_eq!(sites(&["roblox.com".into()]), ["roblox.com"]);
        assert_eq!(UDP[1].request.len(), 20); // a STUN header
    }

    #[test]
    fn a_site_is_as_good_as_its_worst_host() {
        let sites = ["roblox.com", "saily.com", "esim.io"].map(String::from);
        let hosts = [("roblox.com", 0), ("saily.com", 1), ("c0.rbxcdn.com", 2), ("tr.rbxcdn.com", 1)].map(|(h, r)| (h.to_string(), r));
        assert_eq!(by_site(&sites, &hosts, |r| r), [("roblox.com".to_string(), 2), ("saily.com".to_string(), 1)]);
    }

    #[test]
    fn probes_only_what_is_on() {
        let mut c = Config::default();
        assert_eq!(c.probe_domains().len(), 30);
        c.toggle_category(0);
        for i in [1, 3, 4] {
            c.toggle_category(i);
        }
        c.toggle_probe("saily.com");
        assert_eq!(c.probe_domains(), ["airalo.com", "holafly.com", "esim.io", "amerikaninsesi.com", "wikileaks.org"]);
        assert!(!c.add_probe("discord.com".into()) && c.add_probe("mine.org".into()));
        assert_eq!(c.probe_domains().last().unwrap(), "mine.org");
        c.remove_probe("mine.org");
        c.remove_probe("wikileaks.org"); // built in, can only be switched off
        assert_eq!(c.probe_domains().last().unwrap(), "wikileaks.org");
        c.toggle_category(0);
        assert_eq!(c.probe_domains()[0], "discord.com");
    }
}

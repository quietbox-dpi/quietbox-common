//! What the quietbox apps share: the configuration, stored as TOML, and the sites the setup tests.
//! Where the file lives is up to the app.
#![forbid(unsafe_code)]

use core_engine::config::Profile;
use serde::{Deserialize, Serialize};
use std::{io, path::Path};

/// Holds the sites the user adds.
pub const CUSTOM: &str = "Custom sites";

/// Safe-for-work sites blocked in Turkey, according to EngelliWeb: https://ifade.org.tr/kacgundur/?lang=tr
const BUILT_IN: [(&str, &[&str]); 6] = [
    ("Gaming & Community", &["discord.com", "roblox.com", "wattpad.com", "newgrounds.com", "arkadium.com", "imvu.com"]),
    ("Developer, Links & Hosting", &["pastebin.com", "rentry.co", "pages.dev", "bitly.com", "cutt.ly", "beacons.ai", "bento.me"]),
    ("eSIM Stores", &["airalo.com", "holafly.com", "saily.com", "esim.io"]),
    ("Radio, Audio & Media", &["tunein.com", "radio.garden", "iheart.com", "shoutcast.com", "laut.fm", "issuu.com", "smashwords.com"]),
    ("Sports & Tickets", &["onefootball.com", "si.com", "nbcsports.com", "talksport.com", "viagogo.com"]),
    ("News & Reference", &["amerikaninsesi.com", "wikileaks.org"]),
];

/// The sites every version before the categories came with.
const OLD_DEFAULTS: [&str; 5] = ["discord.com", "roblox.com", "wattpad.com", "itch.io", "newgrounds.com"];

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
    /// Only read, from files older than the categories.
    #[serde(skip_serializing)]
    pub test_domains: Vec<String>,
    /// A blocked site that the last setup opened, for checking whether the bypass works.
    pub health_site: String,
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
            test_domains: vec![],
            health_site: String::new(),
            accent: "#80D4C8".into(),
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
            Ok(s) => {
                let mut c: Self = toml::from_str(&s).map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e.message().to_string()))?;
                for d in std::mem::take(&mut c.test_domains) {
                    if !OLD_DEFAULTS.contains(&&*d) {
                        c.add_probe(d);
                    }
                }
                Ok(c)
            }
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

    /// The domains to test.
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
        std::fs::write(&path, "test_domains = ['discord.com', 'itch.io', 'airalo.com', 'mine.org']").unwrap();
        let c = Config::load(&path).unwrap();
        assert_eq!(c.categories.last().unwrap().probes, [Probe { domain: "mine.org".into(), enabled: true }]);
        c.save(&path).unwrap();
        assert_eq!(Config::load(&path).unwrap(), c);
        std::fs::write(&path, "enabled = 5").unwrap();
        assert!(Config::load(&path).is_err());
        std::fs::remove_dir_all(path.parent().unwrap()).unwrap();
        assert_eq!(clean_domain(" https://*.Itch.io/x").unwrap(), "itch.io");
        assert!(clean_domain("a b.com").is_none() && clean_domain("localhost").is_none());
    }

    #[test]
    fn probes_only_what_is_on() {
        let mut c = Config::default();
        assert_eq!(c.probe_domains().len(), 31);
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

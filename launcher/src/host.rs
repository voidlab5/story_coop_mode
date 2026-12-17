//! Hosting a session: `tools/tester-release/Host-Server.ps1` in a window. Writes `server\revived-server.toml`
//! (the same keys) and runs `revived-server.exe --config <it>`, its output kept in `server\server-<time>.log`.

use std::io;
use std::net::Ipv4Addr;
use std::path::{Path, PathBuf};

#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct HostSettings {
    /// The address to host on: this PC's Radmin VPN or Hamachi IPv4 (or 0.0.0.0 for every network).
    pub bind: String,
    pub port: u16,
    pub max_players: u8,
    pub motd: String,
    /// World sync: the first player's game supplies traffic and pedestrians for everyone.
    pub world_sync: bool,
    /// A139: the server list entry: name (48 characters), description (200), tags (up to 5, comma-separated).
    pub name: String,
    pub description: String,
    pub tags: String,
    /// A139: "local" (address / VPN), "private" (join code), "public" (listed). Only "local" works until the code
    /// and list services run (P2.4, P2.6).
    pub lobby: String,
    /// B129: "off", "opt-in", "on" or "teams".
    pub pvp: String,
    /// The Splitscreen card: a second player on this PC plays too (two games), on a controller. Launcher only,
    /// not in the server's file; saved with presets.
    pub splitscreen: bool,
    pub split_layout: crate::split::Layout,
    /// Not saved: typed each time.
    #[serde(skip)]
    pub password: String,
}

impl Default for HostSettings {
    fn default() -> Self {
        Self {
            bind: String::new(),
            port: crate::join::DEFAULT_PORT,
            max_players: 16,
            motd: "ReVIved session".into(),
            world_sync: true,
            name: String::new(),
            description: String::new(),
            tags: String::new(),
            lobby: "local".into(),
            pvp: "on".into(),
            splitscreen: false,
            split_layout: crate::split::Layout::SideBySide,
            password: String::new(),
        }
    }
}

fn quoted(s: &str) -> String {
    // A TOML basic string; the server's motd and password are plain text.
    let mut out = String::from('"');
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            c if c.is_control() => {}
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

/// What the server reads (`server/revived-server.example.toml` documents every key).
pub fn server_toml(s: &HostSettings) -> String {
    format!(
        "# Written by the ReVIved Launcher {}\nport = {}\nbind = {}\npassword = {}\nmax_players = {}\nmotd = {}\nambient = {}\nname = {}\ndescription = {}\ntags = {}\nlobby = {}\npvp = {}\n",
        crate::VERSION,
        s.port,
        quoted(s.bind.trim()),
        quoted(&s.password),
        s.max_players.clamp(1, 16),
        quoted(&s.motd),
        s.world_sync,
        quoted(&revived_proto::info::clean(&s.name, revived_proto::info::MAX_SERVER_NAME)),
        quoted(&revived_proto::info::clean(&s.description, revived_proto::info::MAX_DESCRIPTION)),
        quoted(&tags(&s.tags).join(", ")),
        quoted(if ["local", "private", "public"].contains(&s.lobby.as_str()) { &s.lobby } else { "local" }),
        quoted(if ["off", "opt-in", "on", "teams"].contains(&s.pvp.as_str()) { &s.pvp } else { "on" }),
    )
}

/// The host's tags as the server keeps them: up to 5, 20 characters each, made up by the host.
pub fn tags(s: &str) -> Vec<String> {
    use revived_proto::info::{clean, MAX_TAG, MAX_TAGS};
    s.split(',').map(|t| clean(t, MAX_TAG)).filter(|t| !t.is_empty()).take(MAX_TAGS).collect()
}

/// A saved Host form (A139 "Save as preset"): everything but the password, which is never saved.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Preset {
    pub name: String,
    pub settings: HostSettings,
}

/// The built-in presets (P3.11): Sandbox, Free-roam PvP, Crime. Bind and port are left as the host has them.
pub fn builtin_presets(base: &HostSettings) -> Vec<Preset> {
    let p = |name: &str, desc: &str, tags: &str, pvp: &str, world: bool| Preset {
        name: name.into(),
        settings: HostSettings {
            name: if base.name.is_empty() { name.into() } else { base.name.clone() },
            description: desc.into(),
            tags: tags.into(),
            pvp: pvp.into(),
            world_sync: world,
            ..base.clone()
        },
    };
    vec![
        p("Sandbox", "Explore together. Nobody can hurt anyone.", "sandbox, chill", "off", true),
        p("Free-roam PvP", "Free roam; PvP is on, /passive to opt out.", "freeroam, pvp", "on", true),
        p("Crime", "Robberies and heists; PvP is your choice.", "crime, robbery", "opt-in", true),
    ]
}

/// What stops hosting.
pub fn check(s: &HostSettings, server_exe: Option<&Path>) -> Vec<String> {
    let mut v = Vec::new();
    match server_exe {
        Some(p) if p.is_file() => {}
        _ => v.push("revived-server.exe not found: keep the launcher in the unzipped ReVIved folder (beside server\\).".into()),
    }
    if s.bind.trim().parse::<Ipv4Addr>().is_err() {
        v.push("Choose the address to host on (your Radmin VPN 26.x.x.x or Hamachi 25.x.x.x address).".into());
    }
    if s.port == 0 {
        v.push("The port is 1 to 65535 (ReVIved's is 7777).".into());
    }
    v
}

/// Which VPN an address belongs to, by its range: Radmin VPN hands out 26.x.x.x, Hamachi 25.x.x.x.
pub fn vpn_of(ip: Ipv4Addr, adapter: &str) -> Option<&'static str> {
    let a = adapter.to_ascii_lowercase();
    if a.contains("radmin") || ip.octets()[0] == 26 {
        Some("Radmin VPN")
    } else if a.contains("hamachi") || ip.octets()[0] == 25 {
        Some("Hamachi")
    } else {
        None
    }
}

/// This PC's IPv4 addresses (no loopback), VPN ones first: (address, adapter, VPN name).
pub fn addresses() -> Vec<(Ipv4Addr, String, Option<&'static str>)> {
    let mut v: Vec<_> = if_addrs::get_if_addrs()
        .unwrap_or_default()
        .into_iter()
        .filter_map(|i| match i.ip() {
            std::net::IpAddr::V4(ip) if !ip.is_loopback() && !ip.is_link_local() => {
                let vpn = vpn_of(ip, &i.name);
                Some((ip, i.name.clone(), vpn))
            }
            _ => None,
        })
        .collect();
    v.sort_by_key(|(ip, _, vpn)| (vpn.is_none(), *ip));
    v.dedup_by_key(|(ip, _, _)| *ip);
    v
}

/// A running server.
pub struct Server {
    child: std::process::Child,
    pub log: PathBuf,
    pub config: PathBuf,
}

impl Server {
    /// Writes the config beside the exe and starts it, its output going to a new log there.
    pub fn start(exe: &Path, s: &HostSettings) -> io::Result<Server> {
        let dir = exe.parent().ok_or_else(|| io::Error::other("no folder"))?;
        let config = dir.join("revived-server.toml");
        std::fs::write(&config, server_toml(s))?;
        let log = dir.join(format!("server-{}.log", crate::join::stamp()));
        let out = std::fs::File::create(&log)?;
        let err = out.try_clone()?;
        let mut cmd = std::process::Command::new(exe);
        cmd.arg("--config").arg(&config).current_dir(dir).stdout(out).stderr(err);
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            cmd.creation_flags(0x0800_0000); // no console window: the launcher shows the output
        }
        Ok(Server { child: cmd.spawn()?, log, config })
    }

    /// None while it runs; its exit code (or -1) once it stopped.
    pub fn exited(&mut self) -> Option<i32> {
        self.child.try_wait().ok().flatten().map(|s| s.code().unwrap_or(-1))
    }

    pub fn stop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

impl Drop for Server {
    fn drop(&mut self) {
        if self.exited().is_none() {
            self.stop();
        }
    }
}

/// The last `n` lines of a log.
pub fn tail(path: &Path, n: usize) -> Vec<String> {
    let text = std::fs::read(path).map(|b| String::from_utf8_lossy(&b).into_owned()).unwrap_or_default();
    let lines: Vec<&str> = text.lines().collect();
    lines[lines.len().saturating_sub(n)..].iter().map(|s| s.to_string()).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn config_matches_host_server_ps1() {
        let s = HostSettings { bind: "26.5.6.7".into(), password: "a\"b\\c".into(), world_sync: false, ..Default::default() };
        let t = server_toml(&s);
        let v: toml::Value = toml::from_str(&t).unwrap();
        assert_eq!(v["port"].as_integer(), Some(7777));
        assert_eq!(v["bind"].as_str(), Some("26.5.6.7"));
        assert_eq!(v["password"].as_str(), Some("a\"b\\c"));
        assert_eq!(v["max_players"].as_integer(), Some(16));
        assert_eq!(v["ambient"].as_bool(), Some(false));
        assert_eq!(v["motd"].as_str(), Some("ReVIved session"));
        assert_eq!(v["lobby"].as_str(), Some("local"));
        assert_eq!(v["pvp"].as_str(), Some("on"));
        let s = HostSettings { tags: "a, ,b,c,d,e,f".into(), lobby: "weird".into(), ..Default::default() };
        let v: toml::Value = toml::from_str(&server_toml(&s)).unwrap();
        assert_eq!(v["tags"].as_str(), Some("a, b, c, d, e"));
        assert_eq!(v["lobby"].as_str(), Some("local"));
    }

    #[test]
    fn vpn_ranges() {
        assert_eq!(vpn_of("26.10.0.1".parse().unwrap(), "Ethernet 3"), Some("Radmin VPN"));
        assert_eq!(vpn_of("25.1.2.3".parse().unwrap(), "x"), Some("Hamachi"));
        assert_eq!(vpn_of("192.168.1.5".parse().unwrap(), "Wi-Fi"), None);
        assert_eq!(vpn_of("10.0.0.2".parse().unwrap(), "Radmin VPN"), Some("Radmin VPN"));
    }

    #[test]
    fn splitscreen_is_launcher_only() {
        let s = HostSettings { splitscreen: true, split_layout: crate::split::Layout::TopBottom, ..Default::default() };
        let t = server_toml(&s);
        assert!(!t.contains("split"));
        // Saved with a preset and read back; older presets without the fields load with it off.
        let p = Preset { name: "Couch".into(), settings: s.clone() };
        let back: Preset = serde_json::from_str(&serde_json::to_string(&p).unwrap()).unwrap();
        assert_eq!(back.settings.split_layout, crate::split::Layout::TopBottom);
        assert!(back.settings.splitscreen);
        let old: HostSettings = serde_json::from_str(r#"{"name":"x"}"#).unwrap();
        assert!(!old.splitscreen);
    }

    #[test]
    fn checks() {
        assert_eq!(check(&HostSettings::default(), None).len(), 2);
        let t = tempfile::tempdir().unwrap();
        let exe = t.path().join("revived-server.exe");
        std::fs::write(&exe, b"MZ").unwrap();
        let s = HostSettings { bind: "26.1.1.1".into(), ..Default::default() };
        assert!(check(&s, Some(&exe)).is_empty());
    }
}

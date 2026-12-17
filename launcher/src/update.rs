//! A139 / P2.8: the updater (Launcher 3.0 "Update" page). Releases come from GitHub (`DerpyLeader/ReVIved-MP`) only.
//!
//! - **Check:** the releases list from api.github.com, read with Windows' own `curl.exe` (in Windows 10 and 11), so the
//!   launcher carries no TLS stack. Stable = releases, Test builds = pre-releases too.
//! - **Download, verify:** the release's `ReVIved-*-Multiplayer-Windows.zip`; its SHA-256 must match GitHub's digest
//!   for the asset when GitHub gives one, and every file installed must match the `SHA256SUMS.txt` inside the zip.
//! - **Back up, install:** the mod (`mods\revived-*.dll`, `server\`, `presets\`) and the launcher are separate. Before
//!   either is replaced, what is there now is copied to `%APPDATA%\ReVIved\versions\<mod|launcher>-<version>\`; the
//!   newest 3 of each are kept, and either one can be rolled back on its own.
//! - **Restart (launcher only):** the new exe is put beside the running one and a small script swaps them once the
//!   launcher has closed, then starts it again (a running exe can't be overwritten on Windows).

use sha2::{Digest, Sha256};
use std::io::Read;
use std::path::{Path, PathBuf};

pub const REPO: &str = "DerpyLeader/ReVIved-MP";
pub const RELEASES_PAGE: &str = "https://github.com/DerpyLeader/ReVIved-MP/releases";
/// How many earlier versions of the mod and of the launcher are kept.
pub const KEEP: usize = 3;

#[derive(Clone, Debug, PartialEq, Default)]
pub struct Asset {
    pub name: String,
    pub url: String,
    pub size: u64,
    /// GitHub's own checksum of the file ("sha256:<hex>"), when it gives one.
    pub sha256: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Default)]
pub struct Release {
    pub tag: String,
    pub name: String,
    pub notes: String,
    pub published: String,
    pub prerelease: bool,
    pub page: String,
    pub assets: Vec<Asset>,
}

impl Release {
    /// The mod version: from the tag (`v0.0.81`) or else the name.
    pub fn mod_version(&self) -> Option<[u16; 3]> {
        parse_version(&self.tag).or_else(|| parse_version(&self.name))
    }
    /// The launcher version, if the notes say it ("Launcher 2.9.0").
    /// Only "Launcher " followed right away by a version counts, so "the Launcher (ReVIved-Launcher.exe) ... 0.0.75"
    /// never reads as launcher 0.0.75.
    pub fn launcher_version(&self) -> Option<[u16; 3]> {
        self.notes.match_indices("Launcher ").find_map(|(i, _)| {
            let rest = &self.notes[i + 9..];
            if rest.starts_with(|c: char| c.is_ascii_digit()) { parse_version(rest) } else { None }
        })
    }
    /// The Windows zip of this release.
    pub fn zip(&self) -> Option<&Asset> {
        self.assets.iter().find(|a| a.name.ends_with("-Multiplayer-Windows.zip")).or_else(|| self.assets.iter().find(|a| a.name.ends_with(".zip")))
    }
    /// The notes as short bullet lines (markdown list markers and headings stripped), at most `n`.
    pub fn bullets(&self, n: usize) -> Vec<String> {
        self.notes
            .lines()
            .map(|l| l.trim().trim_start_matches(['-', '*', '#', ' ']).trim().replace("**", "").replace('`', ""))
            .filter(|l| !l.is_empty() && !l.starts_with("```") && !l.starts_with('|'))
            .take(n)
            .collect()
    }
}

/// The first `a.b.c` in `s`.
pub fn parse_version(s: &str) -> Option<[u16; 3]> {
    let start = s.find(|c: char| c.is_ascii_digit())?;
    let mut parts = s[start..].split(|c: char| !c.is_ascii_digit()).take(3);
    let mut v = [0u16; 3];
    for x in &mut v {
        *x = parts.next()?.parse().ok()?;
    }
    Some(v)
}

pub fn version_text(v: [u16; 3]) -> String {
    format!("{}.{}.{}", v[0], v[1], v[2])
}

/// The releases in GitHub's JSON (`GET /repos/{owner}/{repo}/releases`), newest first, drafts left out.
pub fn parse_releases(json: &str) -> Result<Vec<Release>, String> {
    let v: serde_json::Value = serde_json::from_str(json).map_err(|e| format!("GitHub's answer isn't JSON: {e}"))?;
    let list = v
        .as_array()
        .ok_or_else(|| v.get("message").and_then(|m| m.as_str()).map_or("GitHub's answer has no releases".to_string(), |m| format!("GitHub: {m}")))?;
    let s = |x: &serde_json::Value, k: &str| x.get(k).and_then(|y| y.as_str()).unwrap_or("").to_string();
    Ok(list
        .iter()
        .filter(|r| !r.get("draft").and_then(|d| d.as_bool()).unwrap_or(false))
        .map(|r| Release {
            tag: s(r, "tag_name"),
            name: s(r, "name"),
            notes: s(r, "body"),
            published: s(r, "published_at"),
            prerelease: r.get("prerelease").and_then(|p| p.as_bool()).unwrap_or(false),
            page: s(r, "html_url"),
            assets: r
                .get("assets")
                .and_then(|a| a.as_array())
                .map(|a| {
                    a.iter()
                        .map(|x| Asset {
                            name: s(x, "name"),
                            url: s(x, "browser_download_url"),
                            size: x.get("size").and_then(|n| n.as_u64()).unwrap_or(0),
                            sha256: x.get("digest").and_then(|d| d.as_str()).and_then(|d| d.strip_prefix("sha256:")).map(|h| h.to_ascii_lowercase()),
                        })
                        .collect()
                })
                .unwrap_or_default(),
        })
        .collect())
}

/// The newest release for the channel (`test`: pre-releases count too).
pub fn latest(list: &[Release], test: bool) -> Option<&Release> {
    list.iter().filter(|r| test || !r.prerelease).filter(|r| r.mod_version().is_some()).max_by_key(|r| r.mod_version())
}

fn curl() -> std::process::Command {
    #[allow(unused_mut)]
    // Windows 10 and 11 ship curl.exe in System32; elsewhere (the Linux preview) it's plain curl.
    let mut c = std::process::Command::new(if cfg!(windows) { "curl.exe" } else { "curl" });
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        c.creation_flags(0x0800_0000); // CREATE_NO_WINDOW
    }
    c
}

/// The releases list, from GitHub.
pub fn fetch_releases() -> Result<Vec<Release>, String> {
    let out = curl()
        .args(["-sSL", "--max-time", "20", "-H", "Accept: application/vnd.github+json", "-H", "User-Agent: ReVIvedMP-Launcher"])
        .arg(format!("https://api.github.com/repos/{REPO}/releases?per_page=20"))
        .output()
        .map_err(|e| format!("couldn't run curl.exe: {e}"))?;
    if !out.status.success() {
        return Err(format!("couldn't reach GitHub: {}", String::from_utf8_lossy(&out.stderr).trim()));
    }
    parse_releases(&String::from_utf8_lossy(&out.stdout))
}

/// Downloads `url` to `to` (following redirects).
pub fn download(url: &str, to: &Path) -> Result<(), String> {
    if let Some(d) = to.parent() {
        std::fs::create_dir_all(d).map_err(|e| e.to_string())?;
    }
    let out = curl().args(["-sSL", "--fail", "--max-time", "600", "-o"]).arg(to).arg(url).output().map_err(|e| format!("couldn't run curl.exe: {e}"))?;
    if out.status.success() {
        Ok(())
    } else {
        Err(format!("download failed: {}", String::from_utf8_lossy(&out.stderr).trim()))
    }
}

pub fn sha256_bytes(b: &[u8]) -> String {
    Sha256::digest(b).iter().map(|x| format!("{x:02x}")).collect()
}

pub fn sha256_file(p: &Path) -> std::io::Result<String> {
    Ok(sha256_bytes(&std::fs::read(p)?))
}

/// The files of a release zip, by their path inside the release folder (the zip's top folder stripped), with the
/// checksums of its SHA256SUMS.txt.
pub struct Unpacked {
    pub files: Vec<(String, Vec<u8>)>,
    pub sums: Vec<(String, String)>,
}

pub fn unpack(zip: &Path) -> Result<Unpacked, String> {
    let f = std::fs::File::open(zip).map_err(|e| e.to_string())?;
    let mut z = zip::ZipArchive::new(f).map_err(|e| format!("not a zip: {e}"))?;
    let mut files = Vec::new();
    for i in 0..z.len() {
        let mut e = z.by_index(i).map_err(|e| e.to_string())?;
        if e.is_dir() {
            continue;
        }
        let name = e.name().map_err(|e| e.to_string())?.replace('\\', "/");
        // Drop the top folder (ReVIved-0.0.81/...); refuse anything that climbs out.
        let rel = name.split_once('/').map_or(name.as_str(), |(_, r)| r).to_string();
        if rel.is_empty() || rel.split('/').any(|p| p == ".." || p.is_empty()) || rel.contains(':') {
            continue;
        }
        let mut b = Vec::new();
        e.read_to_end(&mut b).map_err(|e| e.to_string())?;
        files.push((rel, b));
    }
    let sums = files
        .iter()
        .find(|(n, _)| n == "SHA256SUMS.txt")
        .map(|(_, b)| {
            String::from_utf8_lossy(b)
                .lines()
                .filter_map(|l| l.split_once("  ").map(|(h, n)| (n.trim().replace('\\', "/"), h.trim().to_ascii_lowercase())))
                .collect()
        })
        .unwrap_or_default();
    Ok(Unpacked { files, sums })
}

impl Unpacked {
    /// Every file `pick` wants, each checked against SHA256SUMS.txt (a file it doesn't list is refused).
    pub fn verified(&self, pick: impl Fn(&str) -> bool) -> Result<Vec<(&str, &[u8])>, String> {
        let mut out = Vec::new();
        for (n, b) in self.files.iter().filter(|(n, _)| pick(n)) {
            let want = self.sums.iter().find(|(m, _)| m == n).map(|(_, h)| h.as_str()).ok_or_else(|| format!("{n} is not in SHA256SUMS.txt"))?;
            if sha256_bytes(b) != want {
                return Err(format!("{n} doesn't match its SHA-256 in SHA256SUMS.txt"));
            }
            out.push((n.as_str(), b.as_slice()));
        }
        if out.is_empty() {
            return Err("the zip has none of the files to install".into());
        }
        Ok(out)
    }
}

/// What makes up the mod in a release folder (everything but the launcher).
pub fn is_mod_file(rel: &str) -> bool {
    rel.starts_with("mods/")
        || rel.starts_with("server/")
        || rel.starts_with("presets/")
        || (!rel.contains('/') && !rel.ends_with(".exe") && rel != "SHA256SUMS.txt")
}

pub fn is_launcher_file(rel: &str) -> bool {
    !rel.contains('/') && rel.ends_with(".exe")
}

/// `%APPDATA%\ReVIved\versions`.
pub fn versions_dir() -> PathBuf {
    crate::config::dir().join("versions")
}

/// A kept version: `kind` "mod" or "launcher", its version text, the folder, when it was kept.
#[derive(Clone, Debug, PartialEq)]
pub struct Kept {
    pub kind: String,
    pub version: String,
    pub dir: PathBuf,
    pub when: std::time::SystemTime,
}

pub fn kept(dir: &Path, kind: &str) -> Vec<Kept> {
    let mut v: Vec<Kept> = std::fs::read_dir(dir)
        .map(|rd| {
            rd.flatten()
                .filter_map(|e| {
                    let name = e.file_name().to_string_lossy().to_string();
                    let version = name.strip_prefix(&format!("{kind}-"))?.to_string();
                    let when = e.metadata().and_then(|m| m.modified()).ok()?;
                    Some(Kept { kind: kind.into(), version, dir: e.path(), when })
                })
                .collect()
        })
        .unwrap_or_default();
    v.sort_by(|a, b| b.when.cmp(&a.when));
    v
}

fn copy_tree(from: &Path, to: &Path, pick: &dyn Fn(&str) -> bool, rel: &str) -> std::io::Result<usize> {
    let mut n = 0;
    for e in std::fs::read_dir(from)?.flatten() {
        let name = e.file_name().to_string_lossy().to_string();
        let r = if rel.is_empty() { name.clone() } else { format!("{rel}/{name}") };
        let p = e.path();
        if p.is_dir() {
            n += copy_tree(&p, &to.join(&name), pick, &r)?;
        } else if pick(&r) {
            std::fs::create_dir_all(to)?;
            std::fs::copy(&p, to.join(&name))?;
            n += 1;
        }
    }
    Ok(n)
}

/// Copies what `pick` selects of the release folder `home` to `versions/<kind>-<version>` (replacing a copy of the same
/// version), then keeps only the newest [`KEEP`] of that kind. Returns the folder.
pub fn back_up(home: &Path, versions: &Path, kind: &str, version: &str, pick: &dyn Fn(&str) -> bool) -> std::io::Result<PathBuf> {
    let to = versions.join(format!("{kind}-{version}"));
    if to.exists() {
        std::fs::remove_dir_all(&to)?;
    }
    std::fs::create_dir_all(&to)?;
    copy_tree(home, &to, pick, "")?;
    for old in kept(versions, kind).into_iter().skip(KEEP) {
        let _ = std::fs::remove_dir_all(&old.dir);
    }
    Ok(to)
}

/// Installs the mod files of a verified zip into `home`: the DLLs in mods\ that aren't in the zip go (they are in the
/// backup), the rest is written over.
pub fn install_mod(home: &Path, files: &[(&str, &[u8])]) -> std::io::Result<usize> {
    let mods = home.join("mods");
    let new_dlls: Vec<&str> = files.iter().filter_map(|(n, _)| n.strip_prefix("mods/")).collect();
    if let Ok(rd) = std::fs::read_dir(&mods) {
        for e in rd.flatten() {
            let n = e.file_name().to_string_lossy().to_string();
            if n.starts_with("revived-") && n.ends_with(".dll") && !new_dlls.contains(&n.as_str()) {
                std::fs::remove_file(e.path())?;
            }
        }
    }
    for (rel, b) in files {
        let p = home.join(rel);
        if let Some(d) = p.parent() {
            std::fs::create_dir_all(d)?;
        }
        std::fs::write(&p, b)?;
    }
    Ok(files.len())
}

/// Puts a kept mod back: the current mod is backed up first (so the roll-back can be undone), then the kept files
/// are written over, DLLs that aren't in it removed.
pub fn roll_back_mod(home: &Path, versions: &Path, current: &str, keep: &Kept) -> std::io::Result<()> {
    let mut files: Vec<(String, Vec<u8>)> = Vec::new();
    fn walk(d: &Path, rel: &str, out: &mut Vec<(String, Vec<u8>)>) -> std::io::Result<()> {
        for e in std::fs::read_dir(d)?.flatten() {
            let name = e.file_name().to_string_lossy().to_string();
            let r = if rel.is_empty() { name.clone() } else { format!("{rel}/{name}") };
            if e.path().is_dir() {
                walk(&e.path(), &r, out)?;
            } else {
                out.push((r, std::fs::read(e.path())?));
            }
        }
        Ok(())
    }
    walk(&keep.dir, "", &mut files)?;
    if !current.is_empty() && current != keep.version {
        back_up(home, versions, "mod", current, &is_mod_file)?;
    }
    let refs: Vec<(&str, &[u8])> = files.iter().map(|(n, b)| (n.as_str(), b.as_slice())).collect();
    install_mod(home, &refs)?;
    Ok(())
}

/// The launcher swap: writes `new` beside the running exe and a script that waits for this process to end, puts
/// the new exe in place and starts it. The caller then closes the launcher.
pub fn stage_launcher(exe: &Path, new: &[u8]) -> std::io::Result<PathBuf> {
    let dir = exe.parent().unwrap_or(Path::new("."));
    let staged = dir.join("ReVIved-Launcher.new.exe");
    std::fs::write(&staged, new)?;
    let script = crate::config::dir().join("swap-launcher.cmd");
    let pid = std::process::id();
    let text = format!(
        "@echo off\r\n:wait\r\ntasklist /fi \"PID eq {pid}\" | find \"{pid}\" >nul && (timeout /t 1 /nobreak >nul & goto wait)\r\nmove /y \"{}\" \"{}\" >nul\r\nstart \"\" \"{}\"\r\n",
        staged.display(),
        exe.display(),
        exe.display()
    );
    std::fs::create_dir_all(crate::config::dir())?;
    std::fs::write(&script, text)?;
    Ok(script)
}

/// Starts the swap script (Windows; does nothing elsewhere).
pub fn run_swap(script: &Path) {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        let _ = std::process::Command::new("cmd.exe").arg("/c").arg(script).creation_flags(0x0800_0000).spawn();
    }
    #[cfg(not(windows))]
    let _ = script;
}

#[cfg(test)]
mod tests {
    use super::*;

    const JSON: &str = r#"[
      {"tag_name":"v0.0.82","name":"ReVIved 0.0.82 (test)","body":"- test build","published_at":"2026-12-10T01:00:00Z","prerelease":true,"draft":false,"html_url":"u2","assets":[]},
      {"tag_name":"v0.0.81","name":"ReVIved 0.0.81","body":"Launcher 2.9.0\n- trainer\n- PvP\n\n## Files\n| a | b |","published_at":"2026-12-10T00:30:00Z","prerelease":false,"draft":false,"html_url":"u1",
       "assets":[{"name":"ReVIved-0.0.81-Multiplayer-Windows.zip","browser_download_url":"https://x/z.zip","size":6315824,"digest":"sha256:ABCDEF"}]},
      {"tag_name":"v0.0.90","name":"draft","body":"","prerelease":false,"draft":true,"assets":[]}
    ]"#;

    #[test]
    fn releases_parse_and_channels_pick() {
        let l = parse_releases(JSON).unwrap();
        assert_eq!(l.len(), 2, "drafts left out");
        let stable = latest(&l, false).unwrap();
        assert_eq!(stable.mod_version(), Some([0, 0, 81]));
        assert_eq!(stable.launcher_version(), Some([2, 9, 0]));
        let loose = Release { notes: "Start the Launcher (ReVIved-Launcher.exe). New in 0.0.75: **fixes**".into(), ..stable.clone() };
        assert_eq!(loose.launcher_version(), None);
        assert_eq!(loose.bullets(1), vec!["Start the Launcher (ReVIved-Launcher.exe). New in 0.0.75: fixes"]);
        assert_eq!(stable.zip().unwrap().sha256.as_deref(), Some("abcdef"));
        assert_eq!(stable.bullets(5), vec!["Launcher 2.9.0", "trainer", "PvP", "Files"]);
        assert_eq!(latest(&l, true).unwrap().tag, "v0.0.82");
        assert!(parse_releases(r#"{"message":"API rate limit exceeded"}"#).unwrap_err().contains("rate limit"));
    }

    fn zip_of(files: &[(&str, &[u8])]) -> Vec<u8> {
        let mut buf = std::io::Cursor::new(Vec::new());
        {
            let mut z = zip::ZipWriter::new(&mut buf);
            let o: zip::write::SimpleFileOptions = zip::write::SimpleFileOptions::default();
            for (n, b) in files {
                z.start_file(format!("ReVIved-0.0.81/{n}"), o).unwrap();
                std::io::Write::write_all(&mut z, b).unwrap();
            }
            z.finish().unwrap();
        }
        buf.into_inner()
    }

    #[test]
    fn install_back_up_keep_three_and_roll_back() {
        let t = tempfile::tempdir().unwrap();
        let (home, versions) = (t.path().join("home"), t.path().join("versions"));
        std::fs::create_dir_all(home.join("mods")).unwrap();
        std::fs::write(home.join("mods/revived-0.0.80-lan.dll"), b"old").unwrap();
        let dll: &[u8] = b"new dll";
        let sums = format!("{}  mods/revived-0.0.81-lan.dll\n{}  ReVIved-Launcher.exe\n", sha256_bytes(dll), sha256_bytes(b"exe"));
        let zip = t.path().join("r.zip");
        std::fs::write(
            &zip,
            zip_of(&[("mods/revived-0.0.81-lan.dll", dll), ("ReVIved-Launcher.exe", b"exe"), ("SHA256SUMS.txt", sums.as_bytes()), ("TESTS.md", b"x")]),
        )
        .unwrap();
        let u = unpack(&zip).unwrap();
        assert!(u.verified(is_mod_file).unwrap_err().contains("TESTS.md is not in SHA256SUMS"), "every file must be listed");
        let files = u.verified(|n| n.starts_with("mods/")).unwrap();
        for v in ["0.0.77", "0.0.78", "0.0.79", "0.0.80"] {
            back_up(&home, &versions, "mod", v, &is_mod_file).unwrap();
            std::thread::sleep(std::time::Duration::from_millis(20));
        }
        assert_eq!(kept(&versions, "mod").iter().map(|k| k.version.as_str()).collect::<Vec<_>>(), vec!["0.0.80", "0.0.79", "0.0.78"], "newest 3 kept");
        install_mod(&home, &files).unwrap();
        assert!(!home.join("mods/revived-0.0.80-lan.dll").exists() && home.join("mods/revived-0.0.81-lan.dll").exists());
        let k = kept(&versions, "mod").into_iter().find(|k| k.version == "0.0.80").unwrap();
        roll_back_mod(&home, &versions, "0.0.81", &k).unwrap();
        assert_eq!(std::fs::read(home.join("mods/revived-0.0.80-lan.dll")).unwrap(), b"old");
        assert!(!home.join("mods/revived-0.0.81-lan.dll").exists());
        assert!(kept(&versions, "mod").iter().any(|k| k.version == "0.0.81"), "the roll-back is undoable");
        // A tampered file is refused.
        let bad = format!("{}  mods/revived-0.0.81-lan.dll\n", sha256_bytes(b"something else"));
        std::fs::write(&zip, zip_of(&[("mods/revived-0.0.81-lan.dll", dll), ("SHA256SUMS.txt", bad.as_bytes())])).unwrap();
        assert!(unpack(&zip).unwrap().verified(is_mod_file).unwrap_err().contains("doesn't match"));
    }

    #[test]
    fn versions_from_text() {
        assert_eq!(parse_version("v0.0.81"), Some([0, 0, 81]));
        assert_eq!(parse_version("ReVIved 0.1.2 (test)"), Some([0, 1, 2]));
        assert_eq!(parse_version("nothing"), None);
    }
}

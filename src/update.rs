//! `kscope update`: replace this binary with the latest GitHub release.
//!
//! Downloads go through the system's `curl` and archives through `tar` (both
//! ship with macOS, Linux distributions and Windows 10+), so updating adds no
//! HTTP client to a tool that otherwise only talks to the Kubernetes API.
//! Every archive is checked against the `.sha256` the release publishes next
//! to it before anything on disk is touched.

use std::path::Path;
use std::process::Command;

use anyhow::{bail, Context, Result};

const REPO: &str = "hknerts/kscope";
const CURRENT: &str = env!("CARGO_PKG_VERSION");

pub fn run(check_only: bool) -> Result<()> {
    let latest = latest_tag()?;
    let latest_version = latest.trim_start_matches('v');
    if !is_newer(latest_version, CURRENT) {
        println!("kscope {CURRENT} is the latest version");
        return Ok(());
    }
    println!("kscope {latest_version} is available (you have {CURRENT})");
    if check_only {
        println!("run `kscope update` to install it");
        return Ok(());
    }

    let exe = std::env::current_exe()
        .and_then(|p| p.canonicalize())
        .context("could not find the running kscope binary")?;
    if let Some(manager) = package_manager(&exe) {
        bail!("this kscope is managed by {manager}; update it there instead");
    }

    let target = target_triple().context(
        "no prebuilt binary for this platform; update with `cargo install --locked --git https://github.com/hknerts/kscope`",
    )?;
    let archive = archive_name(target);
    let url = format!("https://github.com/{REPO}/releases/download/{latest}/{archive}");

    let work = std::env::temp_dir().join(format!("kscope-update-{}", std::process::id()));
    // Fails if the directory exists: in a shared /tmp another user could
    // have created it in advance to swap the download. Private to us.
    #[cfg(unix)]
    let builder = {
        use std::os::unix::fs::DirBuilderExt;
        let mut builder = std::fs::DirBuilder::new();
        builder.mode(0o700);
        builder
    };
    #[cfg(not(unix))]
    let builder = std::fs::DirBuilder::new();
    builder
        .create(&work)
        .with_context(|| format!("could not create {}", work.display()))?;
    let result = install(&url, &archive, &work, &exe);
    let _ = std::fs::remove_dir_all(&work);
    result?;

    println!("updated {} to kscope {latest_version}", exe.display());
    Ok(())
}

fn install(url: &str, archive: &str, work: &Path, exe: &Path) -> Result<()> {
    let archive_path = work.join(archive);
    println!("downloading {url}");
    download(url, &archive_path)?;
    let sums = String::from_utf8(fetch(&format!("{url}.sha256"))?)
        .context("the release's .sha256 is not text")?;
    let expected = expected_sha256(&sums).context("the release's .sha256 holds no hash")?;
    let actual = sha256_hex(&std::fs::read(&archive_path)?);
    if actual != expected {
        bail!("checksum mismatch for {archive}: expected {expected}, got {actual}; nothing was changed");
    }

    let status = Command::new("tar")
        .arg("-xf")
        .arg(&archive_path)
        .arg("-C")
        .arg(work)
        .status()
        .context("could not run tar")?;
    if !status.success() {
        bail!("could not unpack {archive}");
    }
    let binary = work.join(if cfg!(windows) {
        "kscope.exe"
    } else {
        "kscope"
    });
    if !binary.is_file() {
        bail!("{archive} holds no kscope binary");
    }
    replace(&binary, exe)
}

/// Swap `new` in for the running binary. Staged next to it first, so the
/// final step is a rename on one filesystem: never a half-written binary.
fn replace(new: &Path, exe: &Path) -> Result<()> {
    let dir = exe.parent().context("the binary has no directory")?;
    let staged = dir.join(".kscope-update.tmp");
    let denied = |e: std::io::Error| {
        if e.kind() == std::io::ErrorKind::PermissionDenied {
            anyhow::anyhow!(
                "no permission to write {}; run `sudo kscope update`",
                dir.display()
            )
        } else {
            e.into()
        }
    };
    // A leftover (or planted) file or link there must not redirect the copy.
    match std::fs::remove_file(&staged) {
        Err(e) if e.kind() != std::io::ErrorKind::NotFound => return Err(denied(e)),
        _ => {}
    }
    std::fs::copy(new, &staged).map_err(denied)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&staged, std::fs::Permissions::from_mode(0o755))?;
    }
    // Windows cannot overwrite a running .exe, but it can rename it.
    if cfg!(windows) {
        let old = exe.with_extension("old.exe");
        let _ = std::fs::remove_file(&old);
        std::fs::rename(exe, &old).map_err(denied)?;
    }
    std::fs::rename(&staged, exe).map_err(|e| {
        let _ = std::fs::remove_file(&staged);
        denied(e)
    })
}

/// The newest release's tag, e.g. `v1.9.0`.
fn latest_tag() -> Result<String> {
    let body = fetch(&format!(
        "https://api.github.com/repos/{REPO}/releases/latest"
    ))
    .context("could not ask GitHub for the latest release")?;
    let json: serde_json::Value =
        serde_json::from_slice(&body).context("GitHub answered with something other than JSON")?;
    json["tag_name"]
        .as_str()
        .map(str::to_string)
        .context("GitHub's answer names no release")
}

fn curl() -> Command {
    let mut cmd = Command::new("curl");
    // HTTPS only, for GitHub's redirects to its download host too.
    cmd.args([
        "-sSfL",
        "--proto",
        "=https",
        "--proto-redir",
        "=https",
        "-A",
        "kscope-updater",
    ]);
    cmd
}

fn fetch(url: &str) -> Result<Vec<u8>> {
    let out = curl()
        .arg(url)
        .output()
        .context("could not run curl; is it installed?")?;
    if !out.status.success() {
        bail!(
            "download failed: {url}: {}",
            String::from_utf8_lossy(&out.stderr).trim()
        );
    }
    Ok(out.stdout)
}

fn download(url: &str, to: &Path) -> Result<()> {
    let status = curl()
        .arg("-o")
        .arg(to)
        .arg(url)
        .status()
        .context("could not run curl; is it installed?")?;
    if !status.success() {
        bail!("download failed: {url}");
    }
    Ok(())
}

/// The release target this binary was built for, as release.yml names it.
fn target_triple() -> Option<&'static str> {
    match (std::env::consts::OS, std::env::consts::ARCH) {
        ("linux", "x86_64") => Some("x86_64-unknown-linux-gnu"),
        ("linux", "aarch64") => Some("aarch64-unknown-linux-gnu"),
        ("macos", "x86_64") => Some("x86_64-apple-darwin"),
        ("macos", "aarch64") => Some("aarch64-apple-darwin"),
        ("windows", "x86_64") => Some("x86_64-pc-windows-msvc"),
        _ => None,
    }
}

fn archive_name(target: &str) -> String {
    if target.contains("windows") {
        format!("kscope-{target}.zip")
    } else {
        format!("kscope-{target}.tar.gz")
    }
}

/// A binary someone else installed should be updated by them.
fn package_manager(exe: &Path) -> Option<&'static str> {
    let path = exe.to_string_lossy();
    if path.starts_with("/nix/store/") {
        Some("Nix")
    } else if path.contains("/Cellar/") {
        Some("Homebrew (`brew upgrade kscope`)")
    } else if path.contains("/scoop/") || path.contains("\\scoop\\") {
        Some("Scoop (`scoop update kscope`)")
    } else if path.contains("/.krew/") || path.contains("\\.krew\\") {
        Some("krew (`kubectl krew upgrade kscope`)")
    } else {
        None
    }
}

/// `1.10.0` > `1.9.3`: numeric, field by field. Anything unparsable is not
/// newer, so a strange tag never triggers a download.
fn is_newer(candidate: &str, current: &str) -> bool {
    fn parse(v: &str) -> Option<Vec<u64>> {
        v.split(['-', '+'])
            .next()?
            .split('.')
            .map(|n| n.parse().ok())
            .collect()
    }
    match (parse(candidate), parse(current)) {
        (Some(a), Some(b)) => a > b,
        _ => false,
    }
}

/// `<hash>  <file>` (shasum) → the hash, lower-cased.
fn expected_sha256(sums: &str) -> Option<String> {
    let hash = sums.split_whitespace().next()?;
    (hash.len() == 64 && hash.chars().all(|c| c.is_ascii_hexdigit()))
        .then(|| hash.to_ascii_lowercase())
}

fn sha256_hex(bytes: &[u8]) -> String {
    ring::digest::digest(&ring::digest::SHA256, bytes)
        .as_ref()
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compares_versions_numerically() {
        assert!(is_newer("1.10.0", "1.9.3"));
        assert!(is_newer("2.0.0", "1.99.99"));
        assert!(!is_newer("1.8.0", "1.8.0"));
        assert!(!is_newer("1.7.9", "1.8.0"));
        assert!(!is_newer("nightly", "1.8.0"));
    }

    #[test]
    fn reads_the_hash_from_a_shasum_line() {
        let hash = "A".repeat(64);
        assert_eq!(
            expected_sha256(&format!("{hash}  kscope-x86_64-apple-darwin.tar.gz\n")),
            Some("a".repeat(64))
        );
        assert_eq!(expected_sha256("not-a-hash file"), None);
        assert_eq!(expected_sha256(""), None);
    }

    #[test]
    fn hashes_like_shasum() {
        assert_eq!(
            sha256_hex(b"abc"),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
    }

    #[test]
    fn names_archives_as_the_release_does() {
        assert_eq!(
            archive_name("aarch64-apple-darwin"),
            "kscope-aarch64-apple-darwin.tar.gz"
        );
        assert_eq!(
            archive_name("x86_64-pc-windows-msvc"),
            "kscope-x86_64-pc-windows-msvc.zip"
        );
    }

    #[test]
    fn leaves_package_managed_binaries_alone() {
        assert!(package_manager(Path::new("/nix/store/abc-kscope/bin/kscope")).is_some());
        assert!(
            package_manager(Path::new("/opt/homebrew/Cellar/kscope/1.8.0/bin/kscope")).is_some()
        );
        assert!(package_manager(Path::new("/usr/local/bin/kscope")).is_none());
    }
}

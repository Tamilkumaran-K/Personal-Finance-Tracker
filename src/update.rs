//! Only public release metadata and the Windows executable go over the network.
use semver::Version;
use serde::Deserialize;
use sha2::{Digest, Sha256};
use std::{fs, io::Write, path::Path, process::Command, time::Duration};
use ureq::tls::{RootCerts, TlsConfig, TlsProvider};

pub const CURRENT: &str = env!("CARGO_PKG_VERSION");
const LATEST: &str =
    "https://api.github.com/repos/Tamilkumaran-K/Personal-Finance-Tracker/releases/latest";
const NAME: &str = "My-Finance.exe";
const MAX_SIZE: u64 = 64 * 1024 * 1024;
type Result<T> = std::result::Result<T, String>;

#[derive(Deserialize)]
struct Release {
    tag_name: String,
    draft: bool,
    prerelease: bool,
    assets: Vec<Asset>,
}

#[derive(Deserialize)]
struct Asset {
    name: String,
    state: String,
    size: u64,
    digest: Option<String>,
}

#[derive(Debug)]
pub struct Update {
    pub version: Version,
    size: u64,
    hash: String,
}

fn select(json: &[u8], current: &Version) -> Result<Option<Update>> {
    let release: Release = serde_json::from_slice(json).map_err(|_| "Invalid GitHub release.")?;
    if release.draft || release.prerelease {
        return Ok(None);
    }
    let version = release
        .tag_name
        .strip_prefix('v')
        .and_then(|tag| Version::parse(tag).ok())
        .ok_or("Unexpected release tag.")?;
    if !version.pre.is_empty() || !version.build.is_empty() || version <= *current {
        return Ok(None);
    }
    let asset = release
        .assets
        .into_iter()
        .find(|a| a.name == NAME && a.state == "uploaded" && (1..=MAX_SIZE).contains(&a.size))
        .ok_or("The Windows download is unavailable. Try again later.")?;
    let hash = asset
        .digest
        .as_deref()
        .and_then(|s| s.strip_prefix("sha256:"))
        .filter(|s| s.len() == 64 && s.bytes().all(|b| b.is_ascii_hexdigit()))
        .ok_or("GitHub did not provide a valid checksum.")?;
    Ok(Some(Update {
        version,
        size: asset.size,
        hash: hash.to_ascii_lowercase(),
    }))
}

fn fetch(url: &str, limit: u64, seconds: u64) -> Result<Vec<u8>> {
    let agent = ureq::Agent::config_builder()
        .tls_config(
            TlsConfig::builder()
                .provider(TlsProvider::NativeTls)
                .root_certs(RootCerts::PlatformVerifier)
                .build(),
        )
        .https_only(true)
        .timeout_global(Some(Duration::from_secs(seconds)))
        .user_agent(concat!("My-Finance/", env!("CARGO_PKG_VERSION")))
        .build()
        .new_agent();
    agent
        .get(url)
        .call()
        .and_then(|mut r| r.body_mut().with_config().limit(limit).read_to_vec())
        .map_err(|_| {
            "Could not download from GitHub. Check your connection or try again later.".into()
        })
}

pub fn check() -> Result<Option<Update>> {
    select(
        &fetch(LATEST, 1024 * 1024, 15)?,
        &Version::parse(CURRENT).unwrap(),
    )
}

impl Update {
    #[cfg(test)]
    pub fn sample() -> Self {
        Self {
            version: Version::new(5, 3, 1),
            size: 1,
            hash: String::new(),
        }
    }

    pub fn download(self) -> Result<Vec<u8>> {
        // Never follow a URL supplied by the release description or asset metadata.
        let url = format!(
            "{}/releases/download/v{}/{NAME}",
            env!("CARGO_PKG_REPOSITORY"),
            self.version
        );
        let bytes = fetch(&url, self.size + 1, 180)?;
        self.verify(&bytes)?;
        Ok(bytes)
    }

    fn verify(&self, bytes: &[u8]) -> Result<()> {
        if bytes.len() as u64 != self.size || format!("{:x}", Sha256::digest(bytes)) != self.hash {
            return Err("Update verification failed. The installed app was left unchanged.".into());
        }
        Ok(())
    }
}

pub fn install(bytes: &[u8]) -> Result<()> {
    let dst = crate::install::exe().map_err(|e| e.to_string())?;
    replace(&dst, bytes, |path| Command::new(path).spawn().map(|_| ()))
}

// Windows allows a running image to be renamed. Keep it for rollback until
// CreateProcess accepts the new image. Both renames stay on the same volume.
fn replace(
    dst: &Path,
    bytes: &[u8],
    launch: impl FnOnce(&Path) -> std::io::Result<()>,
) -> Result<()> {
    let dir = dst.parent().ok_or("Missing installation directory.")?;
    let stage = || -> std::io::Result<_> {
        let mut file = tempfile::NamedTempFile::new_in(dir)?;
        file.write_all(bytes)?;
        file.as_file().sync_all()?;
        Ok(file.into_temp_path())
    };
    let staged = stage().map_err(|e| format!("Could not save the update. {e}"))?;
    let old = dst.with_extension("previous.exe");
    fs::rename(dst, &old).map_err(|e| {
        format!("Could not move the running app. Close any other copies and try again. {e}")
    })?;
    if let Err(err) = fs::rename(&staged, dst).and_then(|_| launch(dst)) {
        fs::rename(&old, dst).map_err(|e| format!("Restore {} manually. {e}", old.display()))?;
        return Err(format!(
            "Could not start the update. Restored the previous version. {err}"
        ));
    }
    let _ = fs::remove_file(old);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn release(tag: &str) -> serde_json::Value {
        json!({"tag_name":tag, "draft":false, "prerelease":false, "assets":[
            {"name": NAME, "state":"uploaded", "size":3,
             "digest": format!("sha256:{:x}", Sha256::digest(b"abc"))}
        ]})
    }

    fn candidate(value: serde_json::Value) -> Result<Option<Update>> {
        select(&serde_json::to_vec(&value).unwrap(), &Version::new(1, 9, 0))
    }

    #[test]
    fn only_newer_stable_windows_releases() {
        for tag in ["v1.8.0", "v1.9.0", "v2.0.0-beta.1", "v1.9.0+local"] {
            assert!(candidate(release(tag)).unwrap().is_none());
        }
        for flag in ["draft", "prerelease"] {
            let mut r = release("v1.10.0");
            r[flag] = json!(true);
            assert!(candidate(r).unwrap().is_none());
        }
        assert!(candidate(release("v1.10.0")).unwrap().is_some());
        assert!(candidate(release("../other")).is_err());
    }

    #[test]
    fn require_valid_digest_size_and_contents() {
        let u = candidate(release("v2.0.0")).unwrap().unwrap();
        assert!(u.verify(b"abc").is_ok());
        assert!(u.verify(b"ab").is_err());
        assert!(u.verify(b"abd").is_err());
        for (key, value) in [
            ("name", json!("Other.exe")),
            ("digest", json!(null)),
            ("size", json!(MAX_SIZE + 1)),
            ("state", json!("open")),
        ] {
            let mut r = release("v2.0.0");
            r["assets"][0][key] = value;
            assert!(candidate(r).is_err());
        }
    }

    #[test]
    fn failed_restart_restores_program() {
        let dir = tempfile::tempdir().unwrap();
        let dst = dir.path().join(NAME);
        fs::write(&dst, b"original").unwrap();
        assert!(replace(&dst, b"invalid", |_| Err(
            std::io::ErrorKind::PermissionDenied.into()
        ))
        .is_err());
        assert_eq!(fs::read(dst).unwrap(), b"original");
    }

    #[test]
    fn replace_running_windows_image_and_preserve_data() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        let data = root.join("My Finance");
        let program = root.join("Programs").join("My Finance");
        fs::create_dir_all(&program).unwrap();
        fs::create_dir_all(&data).unwrap();
        let dst = program.join(NAME);
        fs::copy(std::env::current_exe().unwrap(), &dst).unwrap();
        fs::write(dst.with_extension("startup"), "off").unwrap();
        fs::write(data.join("Finance.json"), br#"{"opening":12345}"#).unwrap();
        let output = Command::new(&dst)
            .args(["--ignored", "--exact", "update::tests::restart_test_copy"])
            .env("FINANCE_TEST_INSTALL", &dst)
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stdout)
        );
        assert!(program.join("restarted").exists());
        assert_eq!(fs::read(dst.with_extension("startup")).unwrap(), b"off");
        assert_eq!(
            fs::read(data.join("Finance.json")).unwrap(),
            br#"{"opening":12345}"#
        );
    }

    #[test]
    #[ignore = "only invoked on a temporary copy by the running image test"]
    fn restart_test_copy() {
        let dst = std::env::current_exe().unwrap();
        assert_eq!(dst.file_name().unwrap(), NAME);
        assert_eq!(
            dst,
            std::path::PathBuf::from(std::env::var_os("FINANCE_TEST_INSTALL").unwrap())
        );
        let bytes = fs::read(&dst).unwrap();
        replace(&dst, &bytes, |path| {
            let output = Command::new(path).arg("--list").output()?;
            assert!(output.status.success());
            fs::write(path.with_file_name("restarted"), output.stdout)
        })
        .unwrap();
    }

    #[test]
    #[ignore = "downloads the latest published Windows build without running it"]
    fn verify_live_release() {
        let latest = fetch(LATEST, 1024 * 1024, 15).unwrap();
        let u = select(&latest, &Version::new(0, 0, 0)).unwrap().unwrap();
        println!("Checking Windows release {}", u.version);
        let bytes = u.download().unwrap();
        assert!(bytes.starts_with(b"MZ"));
    }
}

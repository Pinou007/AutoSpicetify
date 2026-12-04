//! Security primitives: domain allowlist, SHA-256 verification, Zip-Slip protection, safe subprocesses.

use sha2::{Digest, Sha256};
use ureq::ResponseExt;
use std::fs::{self, File};
use std::io::{self, Read};
use std::path::{Component, Path, PathBuf};
use std::process::{Command, Output, Stdio};

#[cfg(windows)]
use std::os::windows::process::CommandExt;

#[cfg(windows)]
pub const CREATE_NO_WINDOW: u32 = 0x08000000;

/// Strict HTTPS host allowlist for all network downloads.
const ALLOWED_HOSTS: &[&str] = &[
    "download.scdn.co",
    "upgrade.scdn.co",
    "api.github.com",
    "github.com",
    "objects.githubusercontent.com",
    "release-assets.githubusercontent.com",
    "raw.githubusercontent.com",
    "go.microsoft.com",
];

/// Validate that a download URL uses HTTPS and belongs to our explicit allowlist.
pub fn validate_download_url(url: &str) -> Result<(), String> {
    let trimmed = url.trim();
    if !trimmed.starts_with("https://") {
        return Err(format!("Blocked non-HTTPS URL: {trimmed}"));
    }
    let after_scheme = &trimmed["https://".len()..];
    let host = after_scheme
        .split(['/', '?', '#'])
        .next()
        .unwrap_or("")
        .split(':')
        .next()
        .unwrap_or("")
        .to_ascii_lowercase();

    if ALLOWED_HOSTS.iter().any(|&allowed| host == allowed) {
        Ok(())
    } else {
        Err(format!("Blocked untrusted download host: {host}"))
    }
}

/// Validate a theme, extension, or custom app identifier (prevents path traversal & CLI injection).
pub fn validate_item_name(name: &str) -> Result<String, String> {
    let trimmed = name.trim();
    if trimmed.is_empty() || trimmed.len() > 128 {
        return Err("Invalid item name length".to_string());
    }
    if trimmed.starts_with('-') {
        return Err("Item name cannot start with '-'".to_string());
    }
    if trimmed.contains("..") || trimmed.contains('/') || trimmed.contains('\\') || trimmed.contains('\0') {
        return Err("Path traversal characters are not allowed".to_string());
    }
    let valid = trimmed
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-' | ' '));
    if !valid {
        return Err("Item name contains disallowed characters".to_string());
    }
    Ok(trimmed.to_string())
}

/// Compute lowercase hex SHA-256 of a file.
pub fn file_sha256(path: &Path) -> Result<String, String> {
    let mut file = File::open(path).map_err(|e| format!("Failed opening file for hash: {e}"))?;
    let mut hasher = Sha256::new();
    let mut buf = [0u8; 65536];
    loop {
        let n = file.read(&mut buf).map_err(|e| format!("Hash read error: {e}"))?;
        if n == 0 {
            break;
        }
        hasher.update(&buf[..n]);
    }
    Ok(hex::encode(hasher.finalize()))
}

/// Verify expected `sha256:<hex>` or `<hex>` against a file.
pub fn verify_sha256(path: &Path, expected: &str) -> Result<(), String> {
    let expected_hex = expected
        .trim()
        .strip_prefix("sha256:")
        .unwrap_or(expected.trim())
        .to_ascii_lowercase();
    let actual = file_sha256(path)?;
    if actual != expected_hex {
        return Err(format!(
            "SHA-256 mismatch for {}: expected {expected_hex}, got {actual}",
            path.display()
        ));
    }
    Ok(())
}

/// Download a file strictly over HTTPS from an allowlisted domain.
pub fn secure_download_to_file(url: &str, dest: &Path) -> Result<(), String> {
    validate_download_url(url)?;
    if let Some(parent) = dest.parent() {
        fs::create_dir_all(parent).map_err(|e| format!("Create dir failed: {e}"))?;
    }
    let agent = ureq::Agent::config_builder()
        .max_redirects(5)
        .build()
        .new_agent();
    let mut resp = agent
        .get(url)
        .header("User-Agent", "AutoSpicetify/1.0.0")
        .call()
        .map_err(|e| format!("Download request failed for {url}: {e}"))?;

    // Re-check final URI host if redirected
    let final_uri = resp.get_uri().to_string();
    validate_download_url(&final_uri)?;

    let tmp = dest.with_extension("download.tmp");
    {
        let mut out = File::create(&tmp).map_err(|e| format!("Create temp file failed: {e}"))?;
        let mut reader = resp.body_mut().as_reader();
        io::copy(&mut reader, &mut out).map_err(|e| format!("Write download failed: {e}"))?;
    }
    if dest.exists() {
        let _ = fs::remove_file(dest);
    }
    fs::rename(&tmp, dest).map_err(|e| format!("Finalize download failed: {e}"))?;
    Ok(())
}

/// Fetch UTF-8 JSON/text strictly over HTTPS from an allowlisted domain.
pub fn secure_get_text(url: &str) -> Result<String, String> {
    validate_download_url(url)?;
    let agent = ureq::Agent::config_builder()
        .max_redirects(5)
        .build()
        .new_agent();
    let mut resp = agent
        .get(url)
        .header("User-Agent", "AutoSpicetify/1.0.0")
        .header("Accept", "application/vnd.github+json")
        .call()
        .map_err(|e| format!("GET request failed for {url}: {e}"))?;
    let final_uri = resp.get_uri().to_string();
    validate_download_url(&final_uri)?;
    resp.body_mut()
        .read_to_string()
        .map_err(|e| format!("Read body failed: {e}"))
}

/// Safely sanitize an archive entry relative path to prevent Zip-Slip traversal.
pub fn safe_archive_subpath(rel: &Path) -> Option<PathBuf> {
    let mut clean = PathBuf::new();
    for comp in rel.components() {
        match comp {
            Component::Normal(part) => clean.push(part),
            Component::CurDir => {}
            Component::ParentDir | Component::RootDir | Component::Prefix(_) => return None,
        }
    }
    if clean.as_os_str().is_empty() {
        None
    } else {
        Some(clean)
    }
}

/// Extract a ZIP archive safely into `dest_dir` (with Zip-Slip guard).
pub fn safe_extract_zip(archive_path: &Path, dest_dir: &Path) -> Result<(), String> {
    let file = File::open(archive_path).map_err(|e| format!("Open zip failed: {e}"))?;
    let mut archive = zip::ZipArchive::new(file).map_err(|e| format!("Read zip failed: {e}"))?;
    fs::create_dir_all(dest_dir).map_err(|e| format!("Create extract dir failed: {e}"))?;

    for i in 0..archive.len() {
        let mut entry = archive.by_index(i).map_err(|e| format!("Zip entry error: {e}"))?;
        let raw_name = entry.enclosed_name().ok_or("Blocked unsafe zip entry path")?;
        let rel = safe_archive_subpath(&raw_name).ok_or("Blocked unsafe zip component")?;
        let out_path = dest_dir.join(rel);

        if entry.is_dir() {
            fs::create_dir_all(&out_path).map_err(|e| format!("Create zip dir failed: {e}"))?;
        } else {
            if let Some(p) = out_path.parent() {
                fs::create_dir_all(p).map_err(|e| format!("Create parent dir failed: {e}"))?;
            }
            let mut out_file = File::create(&out_path).map_err(|e| format!("Create extracted file failed: {e}"))?;
            io::copy(&mut entry, &mut out_file).map_err(|e| format!("Extract file failed: {e}"))?;
        }
    }
    Ok(())
}

/// Extract a `.tar.gz` archive safely into `dest_dir` (used on macOS).
pub fn safe_extract_targz(archive_path: &Path, dest_dir: &Path) -> Result<(), String> {
    let file = File::open(archive_path).map_err(|e| format!("Open tar.gz failed: {e}"))?;
    let gz = flate2::read::GzDecoder::new(file);
    let mut tar = tar::Archive::new(gz);
    fs::create_dir_all(dest_dir).map_err(|e| format!("Create extract dir failed: {e}"))?;

    for entry_res in tar.entries().map_err(|e| format!("Tar read error: {e}"))? {
        let mut entry = entry_res.map_err(|e| format!("Tar entry error: {e}"))?;
        let path = entry.path().map_err(|e| format!("Tar path error: {e}"))?;
        let rel = safe_archive_subpath(&path).ok_or("Blocked unsafe tar entry path")?;
        let out_path = dest_dir.join(rel);
        if entry.header().entry_type().is_dir() {
            fs::create_dir_all(&out_path).map_err(|e| format!("Tar mkdir error: {e}"))?;
        } else if entry.header().entry_type().is_file() {
            if let Some(p) = out_path.parent() {
                fs::create_dir_all(p).map_err(|e| format!("Tar parent mkdir error: {e}"))?;
            }
            entry.unpack(&out_path).map_err(|e| format!("Tar unpack error: {e}"))?;
        }
    }
    Ok(())
}

/// Strip ANSI terminal color/control escape sequences (e.g. `\x1b[31m`).
pub fn strip_ansi_codes(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let mut chars = input.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '\x1b' {
            if chars.peek() == Some(&'[') {
                chars.next();
                for nc in chars.by_ref() {
                    if nc.is_ascii_alphabetic() {
                        break;
                    }
                }
            }
        } else {
            out.push(c);
        }
    }
    out
}

/// Spawn a subprocess without shell interpolation and with hidden console window on Windows.
pub fn run_hidden_command(program: &Path, args: &[&str]) -> Result<Output, String> {
    let mut cmd = Command::new(program);
    cmd.args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    #[cfg(windows)]
    {
        cmd.creation_flags(CREATE_NO_WINDOW);
    }
    cmd.output()
        .map_err(|e| format!("Failed executing {}: {e}", program.display()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_url_allowlist() {
        assert!(validate_download_url("https://download.scdn.co/SpotifyFullSetup.exe").is_ok());
        assert!(validate_download_url("https://github.com/spicetify/cli/releases/latest").is_ok());
        assert!(validate_download_url("http://download.scdn.co/SpotifySetup.exe").is_err());
        assert!(validate_download_url("https://evil.example.com/payload.exe").is_err());
    }

    #[test]
    fn test_item_name_validation() {
        assert!(validate_item_name("marketplace").is_ok());
        assert!(validate_item_name("adblock.js").is_ok());
        assert!(validate_item_name("../evil").is_err());
        assert!(validate_item_name("--flag").is_err());
        assert!(validate_item_name("a/b").is_err());
    }

    #[test]
    fn test_safe_archive_subpath() {
        assert!(safe_archive_subpath(Path::new("Themes/Sleek/user.css")).is_some());
        assert!(safe_archive_subpath(Path::new("../outside.txt")).is_none());
        assert!(safe_archive_subpath(Path::new("/etc/passwd")).is_none());
    }

    #[test]
    fn test_sha256_and_zip_extraction_safety() {
        let tmp = std::env::temp_dir().join("autospicetify_sec_test");
        let _ = fs::remove_dir_all(&tmp);
        fs::create_dir_all(&tmp).unwrap();

        let sample = tmp.join("hello.txt");
        fs::write(&sample, b"autospicetify-test").unwrap();
        let digest = file_sha256(&sample).unwrap();
        assert!(verify_sha256(&sample, &format!("sha256:{digest}")).is_ok());
        assert!(verify_sha256(&sample, "0000000000000000").is_err());

        // Create clean zip and extract
        let zpath = tmp.join("ok.zip");
        {
            use std::io::Write;
            let f = File::create(&zpath).unwrap();
            let mut w = zip::ZipWriter::new(f);
            w.start_file("sub/item.txt", zip::write::SimpleFileOptions::default()).unwrap();
            w.write_all(b"clean-data").unwrap();
            w.finish().unwrap();
        }
        let out_dir = tmp.join("out");
        assert!(safe_extract_zip(&zpath, &out_dir).is_ok());
        assert_eq!(fs::read_to_string(out_dir.join("sub/item.txt")).unwrap(), "clean-data");

        assert_eq!(strip_ansi_codes("\x1b[31merror\x1b[0m ok"), "error ok");

        let _ = fs::remove_dir_all(&tmp);
    }
}

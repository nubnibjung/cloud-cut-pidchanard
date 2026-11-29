//! Locating and probing media files.
use tokio::time::Duration;

use crate::core::config::Config;

/// Where ffmpeg should read an asset from: a local file, or a short-lived signed R2
/// link. None when the file is missing or the URL isn't in this app's own storage.
pub(crate) async fn media_input(config: &Config, url: &str) -> Result<String, Missing> {
    if let Some(path) = crate::infra::storage::local_upload_path(config, url) {
        return if path.exists() { Ok(path.display().to_string()) } else { Err(Missing::WipedFromDisk) };
    }
    let Some(r2) = config.r2.as_ref() else { return Err(Missing::NoStorage) };
    let Some(key) = r2.key_from_public_url(url) else { return Err(Missing::NoStorage) };
    match r2.exists(&key).await {
        Ok(true) => {}
        Ok(false) => return Err(Missing::NotInBucket),
        Err(e) => return Err(Missing::StorageError(e)),
    }
    // Long enough for a 30-minute render plus seeking
    Ok(r2.presign("GET", &key, Duration::from_secs(2 * 60 * 60)))
}

/// Why a clip's file couldn't be opened, so the export error can say what to do.
#[derive(Debug)]
pub(crate) enum Missing {
    /// Stored on the server's disk, which has since been wiped (deploy/restart on Render).
    WipedFromDisk,
    /// Stored somewhere this server doesn't use now: on a disk of another host, or in
    /// R2 while R2 isn't configured.
    NoStorage,
    NotInBucket,
    StorageError(String),
}

pub(crate) fn missing_media_message(config: &Config, reasons: &[Missing]) -> String {
    if let Some(Missing::StorageError(e)) = reasons.iter().find(|r| matches!(r, Missing::StorageError(_))) {
        return format!("Couldn't read the clips from file storage ({e}). Check the R2 keys and bucket on the server.");
    }
    if reasons.iter().any(|r| matches!(r, Missing::NotInBucket)) {
        return "The clips' files aren't in file storage. Upload the clips again, then export.".to_string();
    }
    if config.r2.is_none() {
        return "The clips' files were lost when the server restarted, and file storage (R2) isn't set up on the server yet. Set the R2_* variables, upload the clips again, then export.".to_string();
    }
    "These clips were uploaded before file storage was set up and are gone. Upload them again, then export.".to_string()
}

pub(crate) fn ffprobe_path() -> String {
    std::env::var("FFPROBE_PATH").unwrap_or_else(|_| "ffprobe".to_string())
}

pub(crate) async fn probe_duration_ms(config: &Config, url: &str) -> Option<i64> {
    let input = media_input(config, url).await.ok()?;
    let out = tokio::process::Command::new(ffprobe_path())
        .args(["-v", "error", "-show_entries", "format=duration", "-of", "csv=p=0", &input])
        .output().await.ok()?;
    if out.status.success() {
        let s = String::from_utf8_lossy(&out.stdout);
        let secs: f64 = s.trim().parse().ok()?;
        Some((secs * 1000.0) as i64)
    } else {
        None
    }
}

pub(crate) async fn media_has_audio(config: &Config, path: &str) -> bool {
    let Ok(out) = tokio::process::Command::new(&config.ffprobe_path)
        .args([
            "-v",
            "error",
            "-select_streams",
            "a:0",
            "-show_entries",
            "stream=index",
            "-of",
            "csv=p=0",
            path,
        ])
        .output()
        .await
    else {
        return false;
    };

    out.status.success() && !String::from_utf8_lossy(&out.stdout).trim().is_empty()
}

use crate::model::{
    AppSettings, ContainerFormat, DownloadItem, QualityPreset, ToolHealth, format_duration,
};
use serde::Deserialize;
use std::path::{Path, PathBuf};
use std::process::Stdio;
use tokio::io::{AsyncBufReadExt, BufReader};
use tokio::process::Command;

/// Progress & lifecycle events emitted by an active `yt-dlp` download task.
#[derive(Debug, Clone)]
pub enum DownloadEvent {
    Progress {
        id: u64,
        percent: f32,
        speed_text: String,
        speed_bps: f32,
        eta: String,
        downloaded: String,
        total: String,
    },
    Merging {
        id: u64,
    },
    Log {
        id: u64,
        line: String,
    },
    Finished {
        id: u64,
        result: Result<Option<PathBuf>, String>,
    },
}

/// Metadata extracted from a single video or playlist item via `yt-dlp --dump-single-json`.
#[derive(Debug, Clone)]
pub struct ProbedEntry {
    pub url: String,
    pub title: String,
    pub channel: Option<String>,
    pub duration: Option<String>,
}

/// Result of probing an input URL with `yt-dlp`.
#[derive(Debug, Clone)]
pub struct ProbeResult {
    pub playlist_title: Option<String>,
    pub entries: Vec<ProbedEntry>,
}

#[derive(Debug, Deserialize)]
struct YtDlpJson {
    title: Option<String>,
    uploader: Option<String>,
    channel: Option<String>,
    duration: Option<f64>,
    webpage_url: Option<String>,
    original_url: Option<String>,
    entries: Option<Vec<YtDlpEntry>>,
}

#[derive(Debug, Deserialize)]
struct YtDlpEntry {
    id: Option<String>,
    title: Option<String>,
    url: Option<String>,
    webpage_url: Option<String>,
    uploader: Option<String>,
    channel: Option<String>,
    duration: Option<f64>,
    ie_key: Option<String>,
}

/// Locate an external binary across the app bundle, user local bin, package managers, and `PATH`.
pub fn resolve_binary(name: &str) -> Option<PathBuf> {
    let bin_name = format!("{name}{}", std::env::consts::EXE_SUFFIX);
    let mut candidates: Vec<PathBuf> = Vec::new();

    if let Ok(exe) = std::env::current_exe()
        && let Some(dir) = exe.parent()
    {
        candidates.push(dir.join(&bin_name));
    }

    if let Some(home) = std::env::var_os("HOME")
        .or_else(|| std::env::var_os("USERPROFILE"))
        .map(PathBuf::from)
    {
        candidates.push(home.join(".local/bin").join(&bin_name));
        #[cfg(target_os = "windows")]
        {
            candidates.push(home.join("scoop").join("shims").join(&bin_name));
        }
    }

    #[cfg(target_os = "macos")]
    {
        candidates.push(PathBuf::from("/opt/homebrew/bin").join(&bin_name));
        candidates.push(PathBuf::from("/usr/local/bin").join(&bin_name));
        candidates.push(PathBuf::from("/usr/bin").join(&bin_name));
    }

    #[cfg(target_os = "windows")]
    {
        if let Some(local_app_data) = std::env::var_os("LOCALAPPDATA").map(PathBuf::from) {
            candidates.push(
                local_app_data
                    .join("Microsoft")
                    .join("WinGet")
                    .join("Links")
                    .join(&bin_name),
            );
        }
        candidates.push(PathBuf::from(r"C:\ProgramData\chocolatey\bin").join(&bin_name));
    }

    if let Some(path_var) = std::env::var_os("PATH") {
        for dir in std::env::split_paths(&path_var) {
            candidates.push(dir.join(&bin_name));
        }
    }

    candidates.into_iter().find(|p| p.is_file())
}

/// Discover `yt-dlp` and `ffmpeg` installations and read their versions.
pub async fn discover_tools() -> ToolHealth {
    let ytdlp_path = resolve_binary("yt-dlp");
    let ffmpeg_path = resolve_binary("ffmpeg");

    let ytdlp_version = match &ytdlp_path {
        Some(path) => read_first_line(path, "--version").await,
        None => None,
    };

    let ffmpeg_version = match &ffmpeg_path {
        Some(path) => read_first_line(path, "-version")
            .await
            .map(|line| {
                line.split_whitespace()
                    .take(3)
                    .collect::<Vec<_>>()
                    .join(" ")
            }),
        None => None,
    };

    ToolHealth {
        ytdlp_path,
        ytdlp_version,
        ffmpeg_path,
        ffmpeg_version,
    }
}

async fn read_first_line(bin: &Path, arg: &str) -> Option<String> {
    let mut cmd = Command::new(bin);
    cmd.arg(arg);
    #[cfg(target_os = "windows")]
    cmd.creation_flags(0x0800_0000);
    let out = cmd.output().await.ok()?;
    if !out.status.success() {
        return None;
    }
    let text = String::from_utf8_lossy(&out.stdout);
    text.lines()
        .next()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
}

/// Probe a URL (single video or playlist) to fetch titles and expand playlists.
pub async fn probe_url(ytdlp_path: PathBuf, url: String) -> Result<ProbeResult, String> {
    let mut cmd = Command::new(&ytdlp_path);
    cmd.args([
        "--dump-single-json",
        "--flat-playlist",
        "--no-warnings",
        "--ignore-errors",
        &url,
    ]);
    #[cfg(target_os = "windows")]
    cmd.creation_flags(0x0800_0000);

    let output = tokio::time::timeout(std::time::Duration::from_secs(25), cmd.output())
        .await
        .map_err(|_| "Metadata lookup timed out after 25s".to_string())?
        .map_err(|e| format!("Failed to launch yt-dlp: {e}"))?;

    if !output.status.success() && output.stdout.is_empty() {
        let stderr = String::from_utf8_lossy(&output.stderr).trim().to_string();
        return Err(if stderr.is_empty() {
            format!("yt-dlp probe exited with {}", output.status)
        } else {
            stderr
        });
    }

    let parsed: YtDlpJson = serde_json::from_slice(&output.stdout)
        .map_err(|e| format!("Could not parse metadata JSON: {e}"))?;

    if let Some(raw_entries) = parsed.entries {
        let entries: Vec<ProbedEntry> = raw_entries
            .into_iter()
            .filter_map(|entry| normalize_playlist_entry(entry))
            .collect();

        if !entries.is_empty() {
            return Ok(ProbeResult {
                playlist_title: parsed.title,
                entries,
            });
        }
    }

    let entry_url = parsed
        .webpage_url
        .or(parsed.original_url)
        .unwrap_or_else(|| url.clone());
    let title = parsed.title.unwrap_or_else(|| entry_url.clone());
    let channel = parsed.channel.or(parsed.uploader);
    let duration = parsed.duration.and_then(format_duration);

    Ok(ProbeResult {
        playlist_title: None,
        entries: vec![ProbedEntry {
            url: entry_url,
            title,
            channel,
            duration,
        }],
    })
}

fn normalize_playlist_entry(entry: YtDlpEntry) -> Option<ProbedEntry> {
    let resolved_url = if let Some(wp) = entry.webpage_url.filter(|s| s.starts_with("http")) {
        wp
    } else if let Some(u) = entry.url.clone().filter(|s| s.starts_with("http")) {
        u
    } else if let (Some(ie), Some(id)) = (entry.ie_key.as_deref(), entry.id.as_deref()) {
        if ie.eq_ignore_ascii_case("youtube") {
            format!("https://www.youtube.com/watch?v={id}")
        } else {
            return None;
        }
    } else {
        entry.url?
    };

    let title = entry
        .title
        .filter(|t| !t.trim().is_empty() && t != "[Private video]" && t != "[Deleted video]")
        .unwrap_or_else(|| resolved_url.clone());

    Some(ProbedEntry {
        url: resolved_url,
        title,
        channel: entry.channel.or(entry.uploader),
        duration: entry.duration.and_then(format_duration),
    })
}

/// Build the exact CLI argument list for `yt-dlp`.
pub fn build_download_args(
    item: &DownloadItem,
    settings: &AppSettings,
    ffmpeg_path: Option<&Path>,
) -> Vec<String> {
    let mut args = vec![
        "--newline".to_string(),
        "--progress".to_string(),
        "--no-color".to_string(),
        "--no-playlist".to_string(),
        "--continue".to_string(),
        "--progress-template".to_string(),
        "download:PULSE|%(progress._percent_str)s|%(progress._speed_str)s|%(progress._eta_str)s|%(progress._downloaded_bytes_str)s|%(progress._total_bytes_str)s|%(progress.speed)s".to_string(),
        "--print".to_string(),
        "after_move:PULSE_FILE:%(filepath)s".to_string(),
    ];

    if let Some(ffmpeg) = ffmpeg_path
        && let Some(parent) = ffmpeg.parent()
    {
        args.push("--ffmpeg-location".to_string());
        args.push(parent.display().to_string());
    }

    let output_template = settings
        .output_dir
        .join("%(title).180B [%(id)s].%(ext)s")
        .display()
        .to_string();
    args.push("-o".to_string());
    args.push(output_template);

    let apple_mp4 = !item.quality.is_audio_only()
        && item.format == ContainerFormat::Mp4
        && settings.apple_compatible_mp4;

    match item.quality {
        QualityPreset::BestVideo => {
            args.push("-f".to_string());
            if apple_mp4 {
                args.push("bv*[vcodec^=avc1]+ba[acodec^=mp4a]/bv*[vcodec^=hvc1]+ba[acodec^=mp4a]/bv*[ext=mp4][vcodec!^=av01][vcodec!^=vp09]+ba[ext=m4a]/bv*+ba/b".to_string());
            } else {
                args.push("bv*+ba/b".to_string());
            }
        }
        QualityPreset::Q1080p => {
            args.push("-f".to_string());
            if apple_mp4 {
                args.push("bv*[height<=1080][vcodec^=avc1]+ba[acodec^=mp4a]/bv*[height<=1080][vcodec^=hvc1]+ba[acodec^=mp4a]/bv*[height<=1080]+ba/b[height<=1080]/b".to_string());
            } else {
                args.push("bv*[height<=1080]+ba/b[height<=1080]/b".to_string());
            }
        }
        QualityPreset::Q720p => {
            args.push("-f".to_string());
            if apple_mp4 {
                args.push("bv*[height<=720][vcodec^=avc1]+ba[acodec^=mp4a]/bv*[height<=720][vcodec^=hvc1]+ba[acodec^=mp4a]/bv*[height<=720]+ba/b[height<=720]/b".to_string());
            } else {
                args.push("bv*[height<=720]+ba/b[height<=720]/b".to_string());
            }
        }
        QualityPreset::Q480p => {
            args.push("-f".to_string());
            if apple_mp4 {
                args.push("bv*[height<=480][vcodec^=avc1]+ba[acodec^=mp4a]/bv*[height<=480][vcodec^=hvc1]+ba[acodec^=mp4a]/bv*[height<=480]+ba/b[height<=480]/b".to_string());
            } else {
                args.push("bv*[height<=480]+ba/b[height<=480]/b".to_string());
            }
        }
        QualityPreset::AudioMp3 => {
            args.push("-x".to_string());
            args.push("--audio-format".to_string());
            args.push("mp3".to_string());
            args.push("--audio-quality".to_string());
            args.push("0".to_string());
        }
        QualityPreset::AudioM4a => {
            args.push("-x".to_string());
            args.push("--audio-format".to_string());
            args.push("m4a".to_string());
            args.push("--audio-quality".to_string());
            args.push("0".to_string());
        }
    }

    if !item.quality.is_audio_only() {
        let merge_ext = match item.format {
            ContainerFormat::Mp4 => Some("mp4"),
            ContainerFormat::Mkv => Some("mkv"),
            ContainerFormat::Webm => Some("webm"),
            ContainerFormat::Auto => None,
        };
        if let Some(ext) = merge_ext {
            args.push("--merge-output-format".to_string());
            args.push(ext.to_string());
        }
        if apple_mp4 {
            // Ensure moov atom is at start of MP4 for QuickTime/Finder QuickLook compatibility.
            args.push("--postprocessor-args".to_string());
            args.push("Merger+ffmpeg:-movflags +faststart".to_string());
        }
    }

    if settings.embed_thumbnail {
        args.push("--embed-thumbnail".to_string());
        args.push("--convert-thumbnails".to_string());
        args.push("jpg".to_string());
    }
    if settings.embed_metadata {
        args.push("--add-metadata".to_string());
    }
    if settings.download_subtitles && !item.quality.is_audio_only() {
        args.push("--write-subs".to_string());
        args.push("--embed-subs".to_string());
        args.push("--sub-langs".to_string());
        args.push("en.*,en".to_string());
    }

    if let Some(browser) = settings.cookies_browser.cli_value() {
        args.push("--cookies-from-browser".to_string());
        args.push(browser.to_string());
    }

    for token in settings.extra_ytdlp_args.split_whitespace() {
        args.push(token.to_string());
    }

    args.push(item.url.clone());
    args
}

/// Execute `yt-dlp` for a single item and forward parsed progress events.
pub async fn run_download<F>(
    ytdlp_path: PathBuf,
    ffmpeg_path: Option<PathBuf>,
    item: DownloadItem,
    settings: AppSettings,
    mut emit: F,
) where
    F: FnMut(DownloadEvent),
{
    let id = item.id;
    if let Err(err) = tokio::fs::create_dir_all(&settings.output_dir).await {
        emit(DownloadEvent::Finished {
            id,
            result: Err(format!("Could not create output folder: {err}")),
        });
        return;
    }

    let args = build_download_args(&item, &settings, ffmpeg_path.as_deref());
    let mut cmd = Command::new(&ytdlp_path);
    cmd.args(&args)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .kill_on_drop(true);
    #[cfg(target_os = "windows")]
    cmd.creation_flags(0x0800_0000);

    let mut child = match cmd.spawn() {
        Ok(c) => c,
        Err(err) => {
            emit(DownloadEvent::Finished {
                id,
                result: Err(format!("Failed to start yt-dlp: {err}")),
            });
            return;
        }
    };

    let stdout = child.stdout.take();
    let stderr = child.stderr.take();

    let (line_tx, mut line_rx) = tokio::sync::mpsc::unbounded_channel::<(bool, String)>();

    if let Some(out) = stdout {
        let tx = line_tx.clone();
        tokio::spawn(async move {
            let mut lines = BufReader::new(out).lines();
            while let Ok(Some(line)) = lines.next_line().await {
                if tx.send((false, line)).is_err() {
                    break;
                }
            }
        });
    }

    if let Some(err) = stderr {
        let tx = line_tx.clone();
        tokio::spawn(async move {
            let mut lines = BufReader::new(err).lines();
            while let Ok(Some(line)) = lines.next_line().await {
                if tx.send((true, line)).is_err() {
                    break;
                }
            }
        });
    }
    drop(line_tx);

    let mut final_output_path: Option<PathBuf> = None;
    let mut last_error_line: Option<String> = None;

    while let Some((is_err, raw_line)) = line_rx.recv().await {
        let line = raw_line.trim().to_string();
        if line.is_empty() {
            continue;
        }

        if let Some(event) = parse_progress_line(id, &line) {
            emit(event);
            continue;
        }

        if let Some(path_str) = line.strip_prefix("PULSE_FILE:") {
            let trimmed = path_str.trim();
            if !trimmed.is_empty() {
                final_output_path = Some(PathBuf::from(trimmed));
            }
            continue;
        }

        if line.starts_with("[Merger]")
            || line.starts_with("[ExtractAudio]")
            || line.starts_with("[EmbedThumbnail]")
            || line.starts_with("[Metadata]")
        {
            if let Some(path) = parse_destination_from_log(&line) {
                final_output_path = Some(path);
            }
            emit(DownloadEvent::Merging { id });
            emit(DownloadEvent::Log { id, line });
            continue;
        }

        if let Some(path) = parse_destination_from_log(&line) {
            final_output_path = Some(path);
        }

        if is_err && line.starts_with("ERROR:") {
            last_error_line = Some(line.trim_start_matches("ERROR:").trim().to_string());
        }

        emit(DownloadEvent::Log { id, line });
    }

    match child.wait().await {
        Ok(status) if status.success() => {
            emit(DownloadEvent::Finished {
                id,
                result: Ok(final_output_path),
            });
        }
        Ok(status) => {
            let msg = last_error_line.unwrap_or_else(|| format!("yt-dlp exited with {status}"));
            emit(DownloadEvent::Finished {
                id,
                result: Err(msg),
            });
        }
        Err(err) => {
            emit(DownloadEvent::Finished {
                id,
                result: Err(format!("Failed waiting for yt-dlp: {err}")),
            });
        }
    }
}

/// Parse a custom `PULSE|...` progress line emitted by `yt-dlp`.
pub fn parse_progress_line(id: u64, line: &str) -> Option<DownloadEvent> {
    let payload = line.strip_prefix("PULSE|")?;
    let parts: Vec<&str> = payload.split('|').collect();
    if parts.len() < 6 {
        return None;
    }

    let percent = parts[0]
        .trim()
        .trim_end_matches('%')
        .parse::<f32>()
        .unwrap_or(0.0)
        .clamp(0.0, 100.0);

    let speed_text = clean_field(parts[1], "--");
    let eta = clean_field(parts[2], "--");
    let downloaded = clean_field(parts[3], "--");
    let total = clean_field(parts[4], "--");
    let raw_bps = parts.get(5).copied().unwrap_or("").trim();

    let speed_bps = raw_bps
        .parse::<f32>()
        .ok()
        .filter(|v| v.is_finite() && *v >= 0.0)
        .or_else(|| parse_human_speed(&speed_text))
        .unwrap_or(0.0);

    Some(DownloadEvent::Progress {
        id,
        percent,
        speed_text,
        speed_bps,
        eta,
        downloaded,
        total,
    })
}

fn clean_field(raw: &str, fallback: &str) -> String {
    let trimmed = raw.trim();
    if trimmed.is_empty() || trimmed == "N/A" || trimmed == "NA" || trimmed == "Unknown" {
        fallback.to_string()
    } else {
        trimmed.to_string()
    }
}

/// Parse human-readable speed strings such as `4.52MiB/s` or `812KiB/s`.
pub fn parse_human_speed(raw: &str) -> Option<f32> {
    let s = raw.trim().trim_end_matches("/s");
    if s.is_empty() || s == "--" {
        return None;
    }
    let split_idx = s
        .find(|c: char| !c.is_ascii_digit() && c != '.')
        .unwrap_or(s.len());
    let num = s[..split_idx].parse::<f32>().ok()?;
    let unit = s[split_idx..].trim();
    let mult = match unit {
        "" | "B" => 1.0,
        "KiB" | "KB" | "kB" => 1024.0,
        "MiB" | "MB" => 1024.0 * 1024.0,
        "GiB" | "GB" => 1024.0 * 1024.0 * 1024.0,
        _ => 1.0,
    };
    Some(num * mult)
}

fn parse_destination_from_log(line: &str) -> Option<PathBuf> {
    if let Some(rest) = line.strip_prefix("[Merger] Merging formats into \"") {
        return rest.strip_suffix('"').map(PathBuf::from);
    }
    if let Some(rest) = line.strip_prefix("[ExtractAudio] Destination: ") {
        return Some(PathBuf::from(rest.trim()));
    }
    if let Some(rest) = line.strip_prefix("[download] Destination: ") {
        return Some(PathBuf::from(rest.trim()));
    }
    if let Some(rest) = line.strip_prefix("[download] ")
        && let Some(path) = rest.strip_suffix(" has already been downloaded")
    {
        return Some(PathBuf::from(path.trim()));
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::extract_urls;

    #[test]
    fn parses_pulse_progress_line() {
        let line = "PULSE| 42.5%|  5.25MiB/s|00:14| 21.00MiB| 49.40MiB|5505024.0";
        let evt = parse_progress_line(7, line).expect("should parse");
        match evt {
            DownloadEvent::Progress {
                id,
                percent,
                speed_text,
                speed_bps,
                eta,
                downloaded,
                total,
            } => {
                assert_eq!(id, 7);
                assert!((percent - 42.5).abs() < 0.01);
                assert_eq!(speed_text, "5.25MiB/s");
                assert!((speed_bps - 5_505_024.0).abs() < 1.0);
                assert_eq!(eta, "00:14");
                assert_eq!(downloaded, "21.00MiB");
                assert_eq!(total, "49.40MiB");
            }
            _ => panic!("unexpected variant"),
        }
    }

    #[test]
    fn parses_human_speed_fallback() {
        let line = "PULSE|12.0%|2.5MiB/s|01:10|3.0MiB|25.0MiB|NA";
        let evt = parse_progress_line(1, line).expect("should parse");
        match evt {
            DownloadEvent::Progress { speed_bps, .. } => {
                assert!((speed_bps - 2.5 * 1024.0 * 1024.0).abs() < 10.0);
            }
            _ => panic!("unexpected variant"),
        }
    }

    #[test]
    fn builds_audio_and_video_args() {
        let mut settings = AppSettings::default();
        let video_item = DownloadItem::new(
            1,
            "https://example.com/v".to_string(),
            None,
            None,
            None,
            QualityPreset::Q1080p,
            ContainerFormat::Mp4,
        );
        let args = build_download_args(
            &video_item,
            &settings,
            Some(Path::new("/usr/local/bin/ffmpeg")),
        );
        assert!(args.iter().any(|a| a.contains("bv*[height<=1080][vcodec^=avc1]+ba[acodec^=mp4a]")));
        assert!(args.contains(&"--merge-output-format".to_string()));
        assert!(args.contains(&"mp4".to_string()));
        assert!(args.contains(&"Merger+ffmpeg:-movflags +faststart".to_string()));

        settings.apple_compatible_mp4 = false;
        let raw_args = build_download_args(&video_item, &settings, None);
        assert!(raw_args.contains(&"bv*[height<=1080]+ba/b[height<=1080]/b".to_string()));

        let audio_item = DownloadItem::new(
            2,
            "https://example.com/a".to_string(),
            None,
            None,
            None,
            QualityPreset::AudioMp3,
            ContainerFormat::Mp4,
        );
        let audio_args = build_download_args(&audio_item, &settings, None);
        assert!(audio_args.contains(&"-x".to_string()));
        assert!(audio_args.contains(&"mp3".to_string()));
        assert!(!audio_args.contains(&"--merge-output-format".to_string()));
    }

    #[test]
    fn extracts_deduplicated_urls() {
        let input = "  https://youtu.be/abc\n(https://vimeo.com/123), https://youtu.be/abc  not-a-url ";
        let urls = extract_urls(input);
        assert_eq!(
            urls,
            vec![
                "https://youtu.be/abc".to_string(),
                "https://vimeo.com/123".to_string()
            ]
        );
    }
}

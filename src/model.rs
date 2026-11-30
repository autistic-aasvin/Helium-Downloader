use iced::{Color, Theme};
use serde::{Deserialize, Serialize};
use std::collections::VecDeque;
use std::fmt;
use std::path::PathBuf;

/// Selectable Helium application icons (theme-matched, minimal, and classic).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum AppIcon {
    #[default]
    MatchTheme,
    Midnight,
    Ocean,
    Aurora,
    Slate,
    LightFrost,
    MinimalDark,
    MinimalLight,
    Classic,
}

impl AppIcon {
    pub const ALL: &'static [AppIcon] = &[
        AppIcon::MatchTheme,
        AppIcon::Midnight,
        AppIcon::Ocean,
        AppIcon::Aurora,
        AppIcon::Slate,
        AppIcon::LightFrost,
        AppIcon::MinimalDark,
        AppIcon::MinimalLight,
        AppIcon::Classic,
    ];

    pub const MIDNIGHT_BYTES: &'static [u8] = include_bytes!("../assets/helium_midnight.png");
    pub const OCEAN_BYTES: &'static [u8] = include_bytes!("../assets/helium_ocean.png");
    pub const AURORA_BYTES: &'static [u8] = include_bytes!("../assets/helium_aurora.png");
    pub const SLATE_BYTES: &'static [u8] = include_bytes!("../assets/helium_slate.png");
    pub const LIGHT_FROST_BYTES: &'static [u8] = include_bytes!("../assets/helium_light_frost.png");
    pub const MINIMAL_DARK_BYTES: &'static [u8] =
        include_bytes!("../assets/helium_minimal_dark.png");
    pub const MINIMAL_LIGHT_BYTES: &'static [u8] =
        include_bytes!("../assets/helium_minimal_light.png");
    pub const CLASSIC_BYTES: &'static [u8] = include_bytes!("../assets/helium_classic.png");

    pub const THUMB_MIDNIGHT_BYTES: &'static [u8] =
        include_bytes!("../assets/thumbs/helium_midnight.png");
    pub const THUMB_OCEAN_BYTES: &'static [u8] =
        include_bytes!("../assets/thumbs/helium_ocean.png");
    pub const THUMB_AURORA_BYTES: &'static [u8] =
        include_bytes!("../assets/thumbs/helium_aurora.png");
    pub const THUMB_SLATE_BYTES: &'static [u8] =
        include_bytes!("../assets/thumbs/helium_slate.png");
    pub const THUMB_LIGHT_FROST_BYTES: &'static [u8] =
        include_bytes!("../assets/thumbs/helium_light_frost.png");
    pub const THUMB_MINIMAL_DARK_BYTES: &'static [u8] =
        include_bytes!("../assets/thumbs/helium_minimal_dark.png");
    pub const THUMB_MINIMAL_LIGHT_BYTES: &'static [u8] =
        include_bytes!("../assets/thumbs/helium_minimal_light.png");
    pub const THUMB_CLASSIC_BYTES: &'static [u8] =
        include_bytes!("../assets/thumbs/helium_classic.png");

    pub fn resolved_bytes(self, theme: AppTheme) -> &'static [u8] {
        match self {
            AppIcon::MatchTheme => match theme {
                AppTheme::Midnight => Self::MIDNIGHT_BYTES,
                AppTheme::Ocean => Self::OCEAN_BYTES,
                AppTheme::Aurora => Self::AURORA_BYTES,
                AppTheme::Slate => Self::SLATE_BYTES,
                AppTheme::LightFrost => Self::LIGHT_FROST_BYTES,
            },
            AppIcon::Midnight => Self::MIDNIGHT_BYTES,
            AppIcon::Ocean => Self::OCEAN_BYTES,
            AppIcon::Aurora => Self::AURORA_BYTES,
            AppIcon::Slate => Self::SLATE_BYTES,
            AppIcon::LightFrost => Self::LIGHT_FROST_BYTES,
            AppIcon::MinimalDark => Self::MINIMAL_DARK_BYTES,
            AppIcon::MinimalLight => Self::MINIMAL_LIGHT_BYTES,
            AppIcon::Classic => Self::CLASSIC_BYTES,
        }
    }
}

impl fmt::Display for AppIcon {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let label = match self {
            AppIcon::MatchTheme => "Match Theme",
            AppIcon::Midnight => "Midnight",
            AppIcon::Ocean => "Ocean",
            AppIcon::Aurora => "Aurora",
            AppIcon::Slate => "Slate",
            AppIcon::LightFrost => "Light Frost",
            AppIcon::MinimalDark => "Minimal Dark",
            AppIcon::MinimalLight => "Minimal Light",
            AppIcon::Classic => "Classic",
        };
        f.write_str(label)
    }
}

/// Selectable Liquid Glass visual themes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum AppTheme {
    #[default]
    Midnight,
    Ocean,
    Aurora,
    Slate,
    LightFrost,
}

impl AppTheme {
    pub const ALL: &'static [AppTheme] = &[
        AppTheme::Midnight,
        AppTheme::Ocean,
        AppTheme::Aurora,
        AppTheme::Slate,
        AppTheme::LightFrost,
    ];

    pub fn iced_theme(self) -> Theme {
        match self {
            AppTheme::LightFrost => Theme::Light,
            _ => Theme::TokyoNightStorm,
        }
    }

    pub fn palette(self) -> ThemePalette {
        match self {
            AppTheme::Midnight => ThemePalette {
                is_light: false,
                window_bg: Color::TRANSPARENT,
                backdrop_top: Color::from_rgba(0.06, 0.11, 0.22, 0.34),
                backdrop_mid: Color::from_rgba(0.04, 0.07, 0.14, 0.38),
                backdrop_bot: Color::from_rgba(0.08, 0.06, 0.18, 0.36),
                text_primary: Color::WHITE,
                text_muted: Color::from_rgba(0.88, 0.93, 1.0, 0.82),
                accent: Color::from_rgb(0.42, 0.88, 1.0),
                accent_end: Color::from_rgb(0.26, 0.64, 0.98),
                border: Color::from_rgba(1.0, 1.0, 1.0, 0.30),
                input_bg: Color::from_rgba(0.05, 0.09, 0.16, 0.64),
                glass_top: Color::from_rgba(0.22, 0.28, 0.42, 0.56),
                glass_bot: Color::from_rgba(0.09, 0.13, 0.22, 0.68),
                modal_bg: Color::from_rgba(0.09, 0.13, 0.22, 0.94),
                scrim_bg: Color::from_rgba(0.02, 0.04, 0.08, 0.72),
            },
            AppTheme::Ocean => ThemePalette {
                is_light: false,
                window_bg: Color::TRANSPARENT,
                backdrop_top: Color::from_rgba(0.04, 0.16, 0.22, 0.34),
                backdrop_mid: Color::from_rgba(0.03, 0.10, 0.16, 0.38),
                backdrop_bot: Color::from_rgba(0.04, 0.14, 0.24, 0.36),
                text_primary: Color::WHITE,
                text_muted: Color::from_rgba(0.85, 0.96, 0.98, 0.82),
                accent: Color::from_rgb(0.28, 0.95, 0.84),
                accent_end: Color::from_rgb(0.22, 0.74, 0.96),
                border: Color::from_rgba(0.82, 0.98, 1.0, 0.30),
                input_bg: Color::from_rgba(0.03, 0.10, 0.14, 0.64),
                glass_top: Color::from_rgba(0.14, 0.30, 0.36, 0.56),
                glass_bot: Color::from_rgba(0.05, 0.14, 0.19, 0.68),
                modal_bg: Color::from_rgba(0.06, 0.15, 0.20, 0.94),
                scrim_bg: Color::from_rgba(0.02, 0.06, 0.09, 0.72),
            },
            AppTheme::Aurora => ThemePalette {
                is_light: false,
                window_bg: Color::TRANSPARENT,
                backdrop_top: Color::from_rgba(0.14, 0.08, 0.26, 0.34),
                backdrop_mid: Color::from_rgba(0.08, 0.06, 0.16, 0.38),
                backdrop_bot: Color::from_rgba(0.06, 0.14, 0.22, 0.36),
                text_primary: Color::WHITE,
                text_muted: Color::from_rgba(0.92, 0.88, 1.0, 0.82),
                accent: Color::from_rgb(0.78, 0.64, 1.0),
                accent_end: Color::from_rgb(0.36, 0.88, 0.86),
                border: Color::from_rgba(0.92, 0.86, 1.0, 0.30),
                input_bg: Color::from_rgba(0.07, 0.06, 0.14, 0.64),
                glass_top: Color::from_rgba(0.26, 0.20, 0.42, 0.56),
                glass_bot: Color::from_rgba(0.11, 0.09, 0.22, 0.68),
                modal_bg: Color::from_rgba(0.12, 0.10, 0.22, 0.94),
                scrim_bg: Color::from_rgba(0.04, 0.02, 0.09, 0.72),
            },
            AppTheme::Slate => ThemePalette {
                is_light: false,
                window_bg: Color::TRANSPARENT,
                backdrop_top: Color::from_rgba(0.12, 0.13, 0.16, 0.36),
                backdrop_mid: Color::from_rgba(0.08, 0.09, 0.11, 0.40),
                backdrop_bot: Color::from_rgba(0.06, 0.07, 0.09, 0.38),
                text_primary: Color::WHITE,
                text_muted: Color::from_rgba(0.90, 0.92, 0.96, 0.82),
                accent: Color::from_rgb(0.76, 0.85, 0.98),
                accent_end: Color::from_rgb(0.52, 0.66, 0.86),
                border: Color::from_rgba(1.0, 1.0, 1.0, 0.28),
                input_bg: Color::from_rgba(0.08, 0.09, 0.11, 0.66),
                glass_top: Color::from_rgba(0.24, 0.26, 0.30, 0.58),
                glass_bot: Color::from_rgba(0.11, 0.12, 0.15, 0.70),
                modal_bg: Color::from_rgba(0.12, 0.13, 0.16, 0.95),
                scrim_bg: Color::from_rgba(0.03, 0.04, 0.05, 0.72),
            },
            AppTheme::LightFrost => ThemePalette {
                is_light: true,
                window_bg: Color::TRANSPARENT,
                backdrop_top: Color::from_rgba(0.94, 0.96, 1.0, 0.42),
                backdrop_mid: Color::from_rgba(0.89, 0.93, 0.98, 0.46),
                backdrop_bot: Color::from_rgba(0.92, 0.95, 1.0, 0.44),
                text_primary: Color::from_rgb(0.07, 0.10, 0.16),
                text_muted: Color::from_rgba(0.12, 0.17, 0.26, 0.80),
                accent: Color::from_rgb(0.05, 0.48, 0.96),
                accent_end: Color::from_rgb(0.18, 0.66, 0.98),
                border: Color::from_rgba(1.0, 1.0, 1.0, 0.86),
                input_bg: Color::from_rgba(1.0, 1.0, 1.0, 0.82),
                glass_top: Color::from_rgba(1.0, 1.0, 1.0, 0.78),
                glass_bot: Color::from_rgba(0.93, 0.96, 1.0, 0.64),
                modal_bg: Color::from_rgba(0.98, 0.99, 1.0, 0.95),
                scrim_bg: Color::from_rgba(0.84, 0.88, 0.95, 0.62),
            },
        }
    }
}

impl fmt::Display for AppTheme {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let label = match self {
            AppTheme::Midnight => "Midnight",
            AppTheme::Ocean => "Ocean",
            AppTheme::Aurora => "Aurora",
            AppTheme::Slate => "Slate",
            AppTheme::LightFrost => "Light Frost",
        };
        f.write_str(label)
    }
}

/// Resolved color palette for the active [`AppTheme`].
#[derive(Debug, Clone, Copy)]
pub struct ThemePalette {
    pub is_light: bool,
    pub window_bg: Color,
    pub backdrop_top: Color,
    pub backdrop_mid: Color,
    pub backdrop_bot: Color,
    pub text_primary: Color,
    pub text_muted: Color,
    pub accent: Color,
    pub accent_end: Color,
    pub border: Color,
    pub input_bg: Color,
    pub glass_top: Color,
    pub glass_bot: Color,
    pub modal_bg: Color,
    pub scrim_bg: Color,
}

/// Video or audio quality preset passed to `yt-dlp`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum QualityPreset {
    #[default]
    BestVideo,
    Q1080p,
    Q720p,
    Q480p,
    AudioMp3,
    AudioM4a,
}

impl QualityPreset {
    pub const ALL: &'static [QualityPreset] = &[
        QualityPreset::BestVideo,
        QualityPreset::Q1080p,
        QualityPreset::Q720p,
        QualityPreset::Q480p,
        QualityPreset::AudioMp3,
        QualityPreset::AudioM4a,
    ];

    pub fn short_label(self) -> &'static str {
        match self {
            QualityPreset::BestVideo => "4K / Max",
            QualityPreset::Q1080p => "1080p",
            QualityPreset::Q720p => "720p",
            QualityPreset::Q480p => "480p",
            QualityPreset::AudioMp3 => "MP3",
            QualityPreset::AudioM4a => "M4A",
        }
    }

    pub fn is_audio_only(self) -> bool {
        matches!(self, QualityPreset::AudioMp3 | QualityPreset::AudioM4a)
    }
}

impl fmt::Display for QualityPreset {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let label = match self {
            QualityPreset::BestVideo => "Best (4K / Max)",
            QualityPreset::Q1080p => "1080p Full HD",
            QualityPreset::Q720p => "720p HD",
            QualityPreset::Q480p => "480p SD",
            QualityPreset::AudioMp3 => "Audio Only (MP3)",
            QualityPreset::AudioM4a => "Audio Only (M4A)",
        };
        f.write_str(label)
    }
}

/// Output container format for merged video downloads.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ContainerFormat {
    #[default]
    Mp4,
    Mkv,
    Webm,
    Auto,
}

impl ContainerFormat {
    pub const ALL: &'static [ContainerFormat] = &[
        ContainerFormat::Mp4,
        ContainerFormat::Mkv,
        ContainerFormat::Webm,
        ContainerFormat::Auto,
    ];
}

impl fmt::Display for ContainerFormat {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let label = match self {
            ContainerFormat::Mp4 => "MP4",
            ContainerFormat::Mkv => "MKV",
            ContainerFormat::Webm => "WebM",
            ContainerFormat::Auto => "Auto",
        };
        f.write_str(label)
    }
}

/// Lifecycle state of an individual queued download.
#[derive(Debug, Clone, PartialEq)]
pub enum DownloadStatus {
    Queued,
    Probing,
    Downloading {
        percent: f32,
        speed_text: String,
        speed_bps: f32,
        eta: String,
        downloaded: String,
        total: String,
    },
    Merging,
    Completed {
        output_path: Option<PathBuf>,
    },
    Paused,
    Failed(String),
}

impl DownloadStatus {
    pub fn is_active(&self) -> bool {
        matches!(
            self,
            DownloadStatus::Probing
                | DownloadStatus::Downloading { .. }
                | DownloadStatus::Merging
        )
    }

    pub fn is_finished(&self) -> bool {
        matches!(self, DownloadStatus::Completed { .. })
    }
}

/// A single item in the download queue.
#[derive(Debug, Clone)]
pub struct DownloadItem {
    pub id: u64,
    pub url: String,
    pub title: String,
    pub channel: Option<String>,
    pub duration: Option<String>,
    pub quality: QualityPreset,
    pub format: ContainerFormat,
    pub status: DownloadStatus,
    pub target_progress: f32,
    pub smooth_progress: f32,
    pub progress_velocity: f32,
    pub card_reveal: f32,
    pub speed_history: VecDeque<f32>,
    pub last_log: Option<String>,
}

impl DownloadItem {
    pub const MAX_SPEED_SAMPLES: usize = 32;

    pub fn new(
        id: u64,
        url: String,
        title: Option<String>,
        channel: Option<String>,
        duration: Option<String>,
        quality: QualityPreset,
        format: ContainerFormat,
    ) -> Self {
        let display_title = title
            .filter(|t| !t.trim().is_empty())
            .unwrap_or_else(|| url.clone());
        Self {
            id,
            url,
            title: display_title,
            channel,
            duration,
            quality,
            format,
            status: DownloadStatus::Queued,
            target_progress: 0.0,
            smooth_progress: 0.0,
            progress_velocity: 0.0,
            card_reveal: 0.0,
            speed_history: VecDeque::from(vec![0.0; 16]),
            last_log: None,
        }
    }

    pub fn push_speed_sample(&mut self, speed_bps: f32) {
        let mb_per_sec = (speed_bps / (1024.0 * 1024.0)).max(0.0);
        if self.speed_history.len() >= Self::MAX_SPEED_SAMPLES {
            self.speed_history.pop_front();
        }
        self.speed_history.push_back(mb_per_sec);
    }

    pub fn current_speed_bps(&self) -> f32 {
        match &self.status {
            DownloadStatus::Downloading { speed_bps, .. } => *speed_bps,
            _ => 0.0,
        }
    }
}

/// Optional browser cookies source for `yt-dlp --cookies-from-browser`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum CookiesBrowser {
    #[default]
    None,
    Safari,
    Chrome,
    Firefox,
    Brave,
    Arc,
}

impl CookiesBrowser {
    pub fn cli_value(self) -> Option<&'static str> {
        match self {
            CookiesBrowser::None => None,
            CookiesBrowser::Safari => Some("safari"),
            CookiesBrowser::Chrome => Some("chrome"),
            CookiesBrowser::Firefox => Some("firefox"),
            CookiesBrowser::Brave => Some("brave"),
            CookiesBrowser::Arc => Some("arc"),
        }
    }
}

impl fmt::Display for CookiesBrowser {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let label = match self {
            CookiesBrowser::None => "None",
            CookiesBrowser::Safari => "Safari",
            CookiesBrowser::Chrome => "Chrome",
            CookiesBrowser::Firefox => "Firefox",
            CookiesBrowser::Brave => "Brave",
            CookiesBrowser::Arc => "Arc",
        };
        f.write_str(label)
    }
}

/// User-configurable downloader settings.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct AppSettings {
    pub output_dir: PathBuf,
    pub max_concurrent: usize,
    pub apple_compatible_mp4: bool,
    pub embed_thumbnail: bool,
    pub embed_metadata: bool,
    pub download_subtitles: bool,
    pub theme: AppTheme,
    pub icon: AppIcon,
    pub cookies_browser: CookiesBrowser,
    pub extra_ytdlp_args: String,
}

impl Default for AppSettings {
    fn default() -> Self {
        let home = std::env::var_os("HOME")
            .or_else(|| std::env::var_os("USERPROFILE"))
            .map(PathBuf::from)
            .unwrap_or_else(|| std::env::temp_dir());
        let downloads = home.join("Downloads").join("Helium");
        Self {
            output_dir: downloads,
            max_concurrent: 2,
            apple_compatible_mp4: true,
            embed_thumbnail: true,
            embed_metadata: true,
            download_subtitles: false,
            theme: AppTheme::Midnight,
            icon: AppIcon::MatchTheme,
            cookies_browser: CookiesBrowser::None,
            extra_ytdlp_args: String::new(),
        }
    }
}

impl AppSettings {
    fn config_path() -> Option<PathBuf> {
        #[cfg(target_os = "macos")]
        {
            let home = std::env::var_os("HOME").map(PathBuf::from)?;
            Some(
                home.join("Library")
                    .join("Application Support")
                    .join("Helium")
                    .join("settings.json"),
            )
        }
        #[cfg(target_os = "windows")]
        {
            let base = std::env::var_os("APPDATA")
                .or_else(|| std::env::var_os("USERPROFILE"))
                .map(PathBuf::from)?;
            Some(base.join("Helium").join("settings.json"))
        }
        #[cfg(not(any(target_os = "macos", target_os = "windows")))]
        {
            let base = std::env::var_os("XDG_CONFIG_HOME")
                .map(PathBuf::from)
                .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".config")))?;
            Some(base.join("Helium").join("settings.json"))
        }
    }

    pub fn load() -> Self {
        let Some(path) = Self::config_path() else {
            return Self::default();
        };
        let Ok(raw) = std::fs::read_to_string(&path) else {
            let defaults = Self::default();
            defaults.save();
            return defaults;
        };
        serde_json::from_str(&raw).unwrap_or_default()
    }

    pub fn save(&self) {
        let Some(path) = Self::config_path() else {
            return;
        };
        if let Some(parent) = path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        if let Ok(json) = serde_json::to_string_pretty(self) {
            let tmp = path.with_extension("json.tmp");
            if std::fs::write(&tmp, &json).is_ok() {
                let _ = std::fs::rename(&tmp, &path);
            } else {
                let _ = std::fs::write(path, json);
            }
        }
    }
}

/// Discovered external CLI tools required for media downloading and muxing.
#[derive(Debug, Clone, Default)]
pub struct ToolHealth {
    pub ytdlp_path: Option<PathBuf>,
    pub ytdlp_version: Option<String>,
    pub ffmpeg_path: Option<PathBuf>,
    pub ffmpeg_version: Option<String>,
}

/// Format seconds into `HH:MM:SS` or `MM:SS`.
pub fn format_duration(seconds: f64) -> Option<String> {
    if !seconds.is_finite() || seconds <= 0.0 {
        return None;
    }
    let total = seconds.round() as u64;
    let hours = total / 3600;
    let mins = (total % 3600) / 60;
    let secs = total % 60;
    if hours > 0 {
        Some(format!("{hours}:{mins:02}:{secs:02}"))
    } else {
        Some(format!("{mins:02}:{secs:02}"))
    }
}

/// Extract valid HTTP(S) URLs from pasted or dropped text.
pub fn extract_urls(raw: &str) -> Vec<String> {
    let mut urls = Vec::new();
    for token in raw.split_whitespace() {
        let cleaned = token.trim_matches(|c: char| {
            matches!(c, '"' | '\'' | '<' | '>' | '(' | ')' | '[' | ']' | ',')
        });
        if (cleaned.starts_with("http://") || cleaned.starts_with("https://"))
            && !urls.iter().any(|u| u == cleaned)
        {
            urls.push(cleaned.to_string());
        }
    }
    urls
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn settings_round_trip_preserves_theme_and_icon() {
        let original = AppSettings {
            theme: AppTheme::Aurora,
            icon: AppIcon::MinimalLight,
            max_concurrent: 3,
            ..AppSettings::default()
        };
        let json = serde_json::to_string(&original).expect("serialize");
        let parsed: AppSettings = serde_json::from_str(&json).expect("deserialize");
        assert_eq!(parsed.theme, AppTheme::Aurora);
        assert_eq!(parsed.icon, AppIcon::MinimalLight);
        assert_eq!(parsed.max_concurrent, 3);
    }
}

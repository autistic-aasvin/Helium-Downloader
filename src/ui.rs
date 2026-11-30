use crate::admin;
use crate::animations::{
    HeroPulseCanvas, ProgressRingCanvas, SpeedWaveCanvas, lerp_exp, step_spring,
};
use crate::macos;
use crate::model::{
    AppIcon, AppSettings, AppTheme, ContainerFormat, CookiesBrowser, DownloadItem, DownloadStatus,
    QualityPreset, ThemePalette, ToolHealth, extract_urls,
};
use crate::updater::{self, UpdateStatus};
use crate::ytdlp::{self, DownloadEvent, ProbeResult};
use iced::gradient;
use iced::keyboard::{self, Key};
use iced::time::{self, Instant};
use iced::widget::{
    button, canvas, column, container, image, mouse_area, opaque, pick_list, progress_bar, row,
    scrollable, space, stack, svg, text, text_input, toggler,
};
use iced::{
    Alignment, Background, Border, Color, Element, Gradient, Length, Padding, Radians, Shadow,
    Size, Subscription, Task, Theme, Vector, theme, window,
};
use std::collections::HashMap;
use std::f32::consts::FRAC_PI_4;
use std::path::PathBuf;
use std::time::Duration;

const GEAR_SVG: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><circle cx="12" cy="12" r="3"/><path d="M19.4 15a1.65 1.65 0 0 0 .33 1.82l.06.06a2 2 0 0 1-2.83 2.83l-.06-.06a1.65 1.65 0 0 0-1.82-.33 1.65 1.65 0 0 0-1 1.51V21a2 2 0 0 1-4 0v-.09A1.65 1.65 0 0 0 9 19.4a1.65 1.65 0 0 0-1.82.33l-.06.06a2 2 0 0 1-2.83-2.83l.06-.06a1.65 1.65 0 0 0 .33-1.82 1.65 1.65 0 0 0-1.51-1H3a2 2 0 0 1 0-4h.09A1.65 1.65 0 0 0 4.6 9a1.65 1.65 0 0 0-.33-1.82l-.06-.06a2 2 0 0 1 2.83-2.83l.06.06a1.65 1.65 0 0 0 1.82.33H9a1.65 1.65 0 0 0 1-1.51V3a2 2 0 0 1 4 0v.09a1.65 1.65 0 0 0 1 1.51 1.65 1.65 0 0 0 1.82-.33l.06-.06a2 2 0 0 1 2.83 2.83l-.06.06a1.65 1.65 0 0 0-.33 1.82V9a1.65 1.65 0 0 0 1.51 1H21a2 2 0 0 1 0 4h-.09a1.65 1.65 0 0 0-1.51 1z"/></svg>"#;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ActiveTab {
    #[default]
    Downloads,
    Settings,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SettingsSubTab {
    #[default]
    General,
    About,
    Admin,
}

/// Application messages driving the Elm-style update loop.
#[derive(Debug, Clone)]
pub enum Message {
    Tick(Instant),
    ToolsDiscovered(ToolHealth),
    SwitchTab(ActiveTab),
    ToggleSettingsTab,
    SelectSettingsSubTab(SettingsSubTab),
    UrlInputChanged(String),
    QualitySelected(QualityPreset),
    FormatSelected(ContainerFormat),
    HeroHovered(bool),
    SubmitUrl,
    PasteFromClipboard,
    ClipboardLoaded {
        text: Option<String>,
        auto: bool,
    },
    Probed {
        placeholder_id: u64,
        original_url: String,
        quality: QualityPreset,
        format: ContainerFormat,
        result: Result<ProbeResult, String>,
    },
    DownloadUpdate(DownloadEvent),
    PauseItem(u64),
    ResumeItem(u64),
    RetryItem(u64),
    RemoveItem(u64),
    CopyUrl(String),
    RevealItem(PathBuf),
    StartAllQueued,
    PauseAllActive,
    ClearCompleted,
    ChooseOutputFolder,
    OutputFolderPicked(Option<PathBuf>),
    OpenOutputFolder,
    SetMaxConcurrent(usize),
    SelectTheme(AppTheme),
    SelectIcon(AppIcon),
    RestartNow,
    DismissRestartPrompt,
    ToggleAppleCompatibleMp4(bool),
    ToggleEmbedThumbnail(bool),
    ToggleEmbedMetadata(bool),
    ToggleSubtitles(bool),
    CheckForUpdates,
    UpdateChecked(UpdateStatus),
    OpenExternalUrl(String),
    VersionTapped,
    AdminPasscodeChanged(String),
    AdminConfirmChanged(String),
    AdminSubmitAuth,
    LockAdmin,
    SelectCookiesBrowser(CookiesBrowser),
    ExtraArgsChanged(String),
    SaveExtraArgs,
    RunYtDlpUpdate,
    YtDlpUpdated(Result<String, String>),
    ResetSettings,
    KeyEvent(keyboard::Event),
    WindowResized(Size),
    WindowEvent(window::Id, window::Event),
    Noop,
}

struct CachedIconHandles {
    midnight: image::Handle,
    ocean: image::Handle,
    aurora: image::Handle,
    slate: image::Handle,
    light_frost: image::Handle,
    minimal_dark: image::Handle,
    minimal_light: image::Handle,
    classic: image::Handle,
}

impl CachedIconHandles {
    fn new() -> Self {
        Self {
            midnight: image::Handle::from_bytes(AppIcon::THUMB_MIDNIGHT_BYTES),
            ocean: image::Handle::from_bytes(AppIcon::THUMB_OCEAN_BYTES),
            aurora: image::Handle::from_bytes(AppIcon::THUMB_AURORA_BYTES),
            slate: image::Handle::from_bytes(AppIcon::THUMB_SLATE_BYTES),
            light_frost: image::Handle::from_bytes(AppIcon::THUMB_LIGHT_FROST_BYTES),
            minimal_dark: image::Handle::from_bytes(AppIcon::THUMB_MINIMAL_DARK_BYTES),
            minimal_light: image::Handle::from_bytes(AppIcon::THUMB_MINIMAL_LIGHT_BYTES),
            classic: image::Handle::from_bytes(AppIcon::THUMB_CLASSIC_BYTES),
        }
    }

    fn get(&self, icon: AppIcon, theme: AppTheme) -> image::Handle {
        match icon {
            AppIcon::MatchTheme => match theme {
                AppTheme::Midnight => self.midnight.clone(),
                AppTheme::Ocean => self.ocean.clone(),
                AppTheme::Aurora => self.aurora.clone(),
                AppTheme::Slate => self.slate.clone(),
                AppTheme::LightFrost => self.light_frost.clone(),
            },
            AppIcon::Midnight => self.midnight.clone(),
            AppIcon::Ocean => self.ocean.clone(),
            AppIcon::Aurora => self.aurora.clone(),
            AppIcon::Slate => self.slate.clone(),
            AppIcon::LightFrost => self.light_frost.clone(),
            AppIcon::MinimalDark => self.minimal_dark.clone(),
            AppIcon::MinimalLight => self.minimal_light.clone(),
            AppIcon::Classic => self.classic.clone(),
        }
    }
}

/// Top-level application state.
pub struct HeliumApp {
    tab: ActiveTab,
    settings_tab: SettingsSubTab,
    url_input: String,
    selected_quality: QualityPreset,
    selected_format: ContainerFormat,
    settings: AppSettings,
    icon_handles: CachedIconHandles,
    tools: ToolHealth,
    queue: Vec<DownloadItem>,
    active_handles: HashMap<u64, iced::task::Handle>,
    next_id: u64,
    probing_count: usize,
    banner_message: Option<(String, bool)>,
    restart_prompt: bool,
    update_status: UpdateStatus,
    version_taps: u8,
    admin_revealed: bool,
    admin_unlocked: bool,
    admin_passcode_input: String,
    admin_confirm_input: String,
    admin_error: Option<String>,
    ytdlp_update_status: Option<String>,
    anim_time: f32,
    wave_phase: f32,
    wave_energy: f32,
    window_focused: bool,
    last_frame: Option<Instant>,
    is_file_hovered: bool,
    hero_hovered: bool,
    drop_glow: f32,
    quality_reveal: f32,
    quality_velocity: f32,
    header_progress: f32,
    header_velocity: f32,
    typing_target: Option<String>,
    typing_progress: f32,
    last_auto_clipboard: Option<String>,
    window_size: Size,
}

impl Default for HeliumApp {
    fn default() -> Self {
        let settings = AppSettings::load();
        Self {
            tab: ActiveTab::Downloads,
            settings_tab: SettingsSubTab::General,
            url_input: String::new(),
            selected_quality: QualityPreset::BestVideo,
            selected_format: ContainerFormat::Mp4,
            settings,
            icon_handles: CachedIconHandles::new(),
            tools: ToolHealth::default(),
            queue: Vec::new(),
            active_handles: HashMap::new(),
            next_id: 1,
            probing_count: 0,
            banner_message: None,
            restart_prompt: false,
            update_status: UpdateStatus::Idle,
            version_taps: 0,
            admin_revealed: false,
            admin_unlocked: false,
            admin_passcode_input: String::new(),
            admin_confirm_input: String::new(),
            admin_error: None,
            ytdlp_update_status: None,
            anim_time: 0.0,
            wave_phase: 0.0,
            wave_energy: 1.0,
            window_focused: true,
            last_frame: None,
            is_file_hovered: false,
            hero_hovered: false,
            drop_glow: 0.0,
            quality_reveal: 0.0,
            quality_velocity: 0.0,
            header_progress: 0.0,
            header_velocity: 0.0,
            typing_target: None,
            typing_progress: 0.0,
            last_auto_clipboard: None,
            window_size: Size::new(820.0, 560.0),
        }
    }
}

impl HeliumApp {
    pub fn boot() -> (Self, Task<Message>) {
        let state = Self::default();
        macos::set_app_icon(state.settings.icon.resolved_bytes(state.settings.theme));
        let discover = Task::perform(ytdlp::discover_tools(), Message::ToolsDiscovered);
        let auto_paste = Task::perform(macos::read_clipboard_text(), |text| {
            Message::ClipboardLoaded { text, auto: true }
        });
        (state, Task::batch([discover, auto_paste]))
    }

    pub fn title(&self) -> String {
        let active = self.active_count();
        if active > 0 {
            format!("Helium — {active} downloading")
        } else {
            "Helium".to_string()
        }
    }

    pub fn theme(&self) -> Theme {
        self.settings.theme.iced_theme()
    }

    pub fn app_style(&self, _theme: &Theme) -> theme::Style {
        let pal = self.settings.theme.palette();
        theme::Style {
            background_color: pal.window_bg,
            text_color: pal.text_primary,
        }
    }

    pub fn subscription(&self) -> Subscription<Message> {
        let frames = if self.needs_animation() {
            time::every(Duration::from_millis(16)).map(Message::Tick)
        } else {
            Subscription::none()
        };
        let keys = keyboard::listen().map(Message::KeyEvent);
        let resizes = window::resize_events().map(|(_id, size)| Message::WindowResized(size));
        let win_events = window::events().map(|(id, ev)| Message::WindowEvent(id, ev));
        Subscription::batch([frames, keys, resizes, win_events])
    }

    fn wave_target_energy(&self) -> f32 {
        if !self.active_handles.is_empty()
            || self.probing_count > 0
            || self.is_file_hovered
            || (self.window_focused && self.hero_hovered && self.tab == ActiveTab::Downloads)
            || self.typing_target.is_some()
        {
            1.0
        } else if self.window_focused && self.tab == ActiveTab::Downloads && self.anim_time < 1.2 {
            0.7
        } else {
            0.0
        }
    }

    fn needs_animation(&self) -> bool {
        let quality_target = if self.has_link_text() { 1.0 } else { 0.0 };
        let header_target = self.header_target();
        self.probing_count > 0
            || self.is_file_hovered
            || self.wave_energy > 0.005
            || self.wave_target_energy() > 0.01
            || self.drop_glow > 0.01
            || self.typing_target.is_some()
            || (self.quality_reveal - quality_target).abs() > 0.002
            || self.quality_velocity.abs() > 0.002
            || (self.header_progress - header_target).abs() > 0.002
            || self.header_velocity.abs() > 0.002
            || !self.active_handles.is_empty()
            || self.queue.iter().any(|item| {
                item.status.is_active()
                    || (item.smooth_progress - item.target_progress).abs() > 0.002
                    || item.card_reveal < 0.99
            })
    }

    fn active_count(&self) -> usize {
        self.active_handles.len()
    }

    fn total_speed_bps(&self) -> f32 {
        self.queue
            .iter()
            .map(DownloadItem::current_speed_bps)
            .sum()
    }

    fn has_link_text(&self) -> bool {
        !self.url_input.trim().is_empty()
    }

    fn header_target(&self) -> f32 {
        if self.tab == ActiveTab::Downloads
            && self.queue.is_empty()
            && self.probing_count == 0
            && !self.has_link_text()
        {
            0.0
        } else {
            1.0
        }
    }

    pub fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::Tick(now) => {
                let dt = self
                    .last_frame
                    .map(|prev| now.duration_since(prev).as_secs_f32())
                    .unwrap_or(1.0 / 60.0)
                    .clamp(0.001, 0.05);
                self.last_frame = Some(now);
                self.anim_time += dt;

                let energy_target = self.wave_target_energy();
                let decay_speed = if energy_target > self.wave_energy { 6.0 } else { 1.6 };
                self.wave_energy = lerp_exp(self.wave_energy, energy_target, decay_speed, dt);
                if self.wave_energy < 0.004 && energy_target == 0.0 {
                    self.wave_energy = 0.0;
                }
                self.wave_phase += dt * (2.1 * self.wave_energy);

                let glow_target = if self.is_file_hovered { 1.0 } else { 0.0 };
                self.drop_glow = lerp_exp(self.drop_glow, glow_target, 10.0, dt);

                // Smooth Apple-like critically-damped springs for Quality reveal & Helium header glide.
                let quality_target = if self.has_link_text() { 1.0 } else { 0.0 };
                step_spring(
                    &mut self.quality_reveal,
                    &mut self.quality_velocity,
                    quality_target,
                    175.0,
                    26.0,
                    dt,
                );
                self.quality_reveal = self.quality_reveal.clamp(0.0, 1.0);

                let h_target = self.header_target();
                step_spring(
                    &mut self.header_progress,
                    &mut self.header_velocity,
                    h_target,
                    165.0,
                    25.0,
                    dt,
                );
                self.header_progress = self.header_progress.clamp(0.0, 1.0);

                if let Some(target) = &self.typing_target {
                    let total_chars = target.chars().count();
                    self.typing_progress += dt * 220.0;
                    let shown = (self.typing_progress.ceil() as usize).min(total_chars);
                    self.url_input = target.chars().take(shown).collect();
                    if shown >= total_chars {
                        self.typing_target = None;
                    }
                }

                for item in &mut self.queue {
                    step_spring(
                        &mut item.smooth_progress,
                        &mut item.progress_velocity,
                        item.target_progress,
                        150.0,
                        22.0,
                        dt,
                    );
                    item.card_reveal = lerp_exp(item.card_reveal, 1.0, 12.0, dt);
                }

                Task::none()
            }
            Message::ToolsDiscovered(health) => {
                if health.ytdlp_path.is_none() {
                    self.banner_message = Some((
                        "yt-dlp was not found on PATH or ~/.local/bin.".to_string(),
                        true,
                    ));
                } else if health.ffmpeg_path.is_none() {
                    self.banner_message = Some((
                        "ffmpeg not found: 4K merging & MP3 extraction require ffmpeg.".to_string(),
                        true,
                    ));
                }
                self.tools = health;
                Task::none()
            }
            Message::SwitchTab(tab) => {
                self.tab = tab;
                if tab == ActiveTab::Settings {
                    self.wave_energy = 0.0;
                }
                self.last_frame = Some(Instant::now());
                Task::none()
            }
            Message::ToggleSettingsTab => {
                self.tab = match self.tab {
                    ActiveTab::Downloads => {
                        self.wave_energy = 0.0;
                        ActiveTab::Settings
                    }
                    ActiveTab::Settings => ActiveTab::Downloads,
                };
                self.last_frame = Some(Instant::now());
                Task::none()
            }
            Message::UrlInputChanged(val) => {
                self.typing_target = None;
                self.url_input = val;
                self.last_frame = Some(Instant::now());
                Task::none()
            }
            Message::QualitySelected(q) => {
                self.selected_quality = q;
                Task::none()
            }
            Message::FormatSelected(f) => {
                self.selected_format = f;
                Task::none()
            }
            Message::HeroHovered(hovered) => {
                self.hero_hovered = hovered;
                if hovered {
                    self.last_frame = Some(Instant::now());
                }
                Task::none()
            }
            Message::PasteFromClipboard => Task::perform(macos::read_clipboard_text(), |text| {
                Message::ClipboardLoaded { text, auto: false }
            }),
            Message::ClipboardLoaded {
                text: maybe_text,
                auto,
            } => {
                if let Some(raw) = maybe_text {
                    let urls = extract_urls(&raw);
                    if !urls.is_empty() {
                        let joined = urls.join(" ");
                        if auto {
                            if !self.url_input.trim().is_empty()
                                || self.last_auto_clipboard.as_deref() == Some(joined.as_str())
                            {
                                return Task::none();
                            }
                            self.last_auto_clipboard = Some(joined.clone());
                        }
                        self.banner_message = None;
                        self.start_typing_animation(joined);
                    } else if !auto {
                        self.start_typing_animation(raw);
                    }
                } else if !auto {
                    self.banner_message =
                        Some(("Clipboard has no text to paste.".to_string(), true));
                }
                Task::none()
            }
            Message::SubmitUrl => {
                let effective = self
                    .typing_target
                    .take()
                    .unwrap_or_else(|| self.url_input.clone());
                let urls = extract_urls(&effective);
                if urls.is_empty() {
                    self.banner_message = Some((
                        "Enter or paste a valid http(s) video or playlist link.".to_string(),
                        true,
                    ));
                    return Task::none();
                }
                self.banner_message = None;
                self.url_input.clear();
                self.last_frame = Some(Instant::now());
                self.enqueue_urls(urls)
            }
            Message::Probed {
                placeholder_id,
                original_url,
                quality,
                format,
                result,
            } => {
                self.probing_count = self.probing_count.saturating_sub(1);
                let Some(pos) = self.queue.iter().position(|item| item.id == placeholder_id)
                else {
                    return Task::none();
                };
                self.queue.remove(pos);

                match result {
                    Ok(probe) => {
                        let count = probe.entries.len();
                        if let Some(pl_title) = &probe.playlist_title {
                            self.banner_message = Some((
                                format!("Queued {count} items from \"{pl_title}\""),
                                false,
                            ));
                        }
                        for (offset, entry) in probe.entries.into_iter().enumerate() {
                            let id = self.alloc_id();
                            let item = DownloadItem::new(
                                id,
                                entry.url,
                                Some(entry.title),
                                entry.channel,
                                entry.duration,
                                quality,
                                format,
                            );
                            self.queue.insert(pos + offset, item);
                        }
                    }
                    Err(err) => {
                        let id = self.alloc_id();
                        let mut item = DownloadItem::new(
                            id,
                            original_url,
                            None,
                            None,
                            None,
                            quality,
                            format,
                        );
                        item.last_log = Some(format!("Probe note: {err}"));
                        self.queue.insert(pos, item);
                    }
                }
                self.dispatch_queued()
            }
            Message::DownloadUpdate(event) => match event {
                DownloadEvent::Progress {
                    id,
                    percent,
                    speed_text,
                    speed_bps,
                    eta,
                    downloaded,
                    total,
                } => {
                    if let Some(item) = self.queue.iter_mut().find(|i| i.id == id) {
                        item.target_progress = (percent / 100.0).clamp(0.0, 1.0);
                        item.push_speed_sample(speed_bps);
                        item.status = DownloadStatus::Downloading {
                            percent,
                            speed_text,
                            speed_bps,
                            eta,
                            downloaded,
                            total,
                        };
                    }
                    Task::none()
                }
                DownloadEvent::Merging { id } => {
                    if let Some(item) = self.queue.iter_mut().find(|i| i.id == id) {
                        item.target_progress = 0.99;
                        item.status = DownloadStatus::Merging;
                    }
                    Task::none()
                }
                DownloadEvent::Log { id, line } => {
                    if let Some(item) = self.queue.iter_mut().find(|i| i.id == id) {
                        item.last_log = Some(line);
                    }
                    Task::none()
                }
                DownloadEvent::Finished { id, result } => {
                    self.active_handles.remove(&id);
                    if let Some(item) = self.queue.iter_mut().find(|i| i.id == id) {
                        match result {
                            Ok(output_path) => {
                                item.target_progress = 1.0;
                                item.status = DownloadStatus::Completed { output_path };
                            }
                            Err(err) => {
                                item.status = DownloadStatus::Failed(err);
                            }
                        }
                    }
                    self.dispatch_queued()
                }
            },
            Message::PauseItem(id) => {
                if let Some(handle) = self.active_handles.remove(&id) {
                    handle.abort();
                }
                if let Some(item) = self.queue.iter_mut().find(|i| i.id == id) {
                    item.status = DownloadStatus::Paused;
                }
                self.dispatch_queued()
            }
            Message::ResumeItem(id) | Message::RetryItem(id) => {
                if let Some(item) = self.queue.iter_mut().find(|i| i.id == id) {
                    if matches!(item.status, DownloadStatus::Failed(_)) {
                        item.target_progress = 0.0;
                        item.smooth_progress = 0.0;
                    }
                    item.status = DownloadStatus::Queued;
                }
                self.dispatch_queued()
            }
            Message::RemoveItem(id) => {
                if let Some(handle) = self.active_handles.remove(&id) {
                    handle.abort();
                }
                self.queue.retain(|i| i.id != id);
                self.last_frame = Some(Instant::now());
                self.dispatch_queued()
            }
            Message::CopyUrl(url) => {
                self.banner_message = Some(("Copied URL to clipboard".to_string(), false));
                Task::perform(macos::copy_to_clipboard(url), |_| Message::Noop)
            }
            Message::RevealItem(path) => {
                Task::perform(macos::reveal_in_finder(path), |_| Message::Noop)
            }
            Message::StartAllQueued => {
                for item in &mut self.queue {
                    if matches!(item.status, DownloadStatus::Paused | DownloadStatus::Failed(_)) {
                        item.status = DownloadStatus::Queued;
                    }
                }
                self.dispatch_queued()
            }
            Message::PauseAllActive => {
                let active_ids: Vec<u64> = self.active_handles.keys().copied().collect();
                for id in active_ids {
                    if let Some(handle) = self.active_handles.remove(&id) {
                        handle.abort();
                    }
                    if let Some(item) = self.queue.iter_mut().find(|i| i.id == id) {
                        item.status = DownloadStatus::Paused;
                    }
                }
                Task::none()
            }
            Message::ClearCompleted => {
                self.queue.retain(|item| !item.status.is_finished());
                self.last_frame = Some(Instant::now());
                Task::none()
            }
            Message::ChooseOutputFolder => Task::perform(
                macos::pick_output_folder(self.settings.output_dir.clone()),
                Message::OutputFolderPicked,
            ),
            Message::OutputFolderPicked(Some(path)) => {
                self.settings.output_dir = path;
                self.settings.save();
                Task::none()
            }
            Message::OutputFolderPicked(None) => Task::none(),
            Message::OpenOutputFolder => Task::perform(
                macos::open_folder(self.settings.output_dir.clone()),
                |_| Message::Noop,
            ),
            Message::SetMaxConcurrent(n) => {
                self.settings.max_concurrent = n.clamp(1, 4);
                self.settings.save();
                self.dispatch_queued()
            }
            Message::SelectTheme(theme) => {
                let prev_bytes = self.settings.icon.resolved_bytes(self.settings.theme);
                self.settings.theme = theme;
                self.settings.save();
                let next_bytes = self.settings.icon.resolved_bytes(self.settings.theme);
                if prev_bytes.as_ptr() != next_bytes.as_ptr() {
                    macos::set_app_icon(next_bytes);
                    self.restart_prompt = true;
                }
                Task::none()
            }
            Message::SelectIcon(icon) => {
                self.settings.icon = icon;
                self.settings.save();
                macos::set_app_icon(self.settings.icon.resolved_bytes(self.settings.theme));
                self.restart_prompt = true;
                Task::none()
            }
            Message::RestartNow => {
                self.settings.save();
                macos::schedule_relaunch();
                iced::exit()
            }
            Message::DismissRestartPrompt => {
                self.restart_prompt = false;
                Task::none()
            }
            Message::ToggleAppleCompatibleMp4(v) => {
                self.settings.apple_compatible_mp4 = v;
                self.settings.save();
                Task::none()
            }
            Message::ToggleEmbedThumbnail(v) => {
                self.settings.embed_thumbnail = v;
                self.settings.save();
                Task::none()
            }
            Message::ToggleEmbedMetadata(v) => {
                self.settings.embed_metadata = v;
                self.settings.save();
                Task::none()
            }
            Message::SelectSettingsSubTab(sub) => {
                self.settings_tab = sub;
                Task::none()
            }
            Message::ToggleSubtitles(v) => {
                self.settings.download_subtitles = v;
                self.settings.save();
                Task::none()
            }
            Message::CheckForUpdates => {
                self.update_status = UpdateStatus::Checking;
                Task::perform(updater::check_for_updates(), Message::UpdateChecked)
            }
            Message::UpdateChecked(status) => {
                self.update_status = status;
                Task::none()
            }
            Message::OpenExternalUrl(url) => {
                Task::perform(macos::open_url(url), |_| Message::Noop)
            }
            Message::VersionTapped => {
                self.version_taps = self.version_taps.saturating_add(1);
                if self.version_taps >= 5 {
                    self.version_taps = 0;
                    self.admin_revealed = true;
                    self.settings_tab = SettingsSubTab::Admin;
                }
                Task::none()
            }
            Message::AdminPasscodeChanged(v) => {
                self.admin_passcode_input = v;
                self.admin_error = None;
                Task::none()
            }
            Message::AdminConfirmChanged(v) => {
                self.admin_confirm_input = v;
                self.admin_error = None;
                Task::none()
            }
            Message::AdminSubmitAuth => {
                if admin::has_admin_key() {
                    if admin::verify_admin_passcode(&self.admin_passcode_input) {
                        self.admin_unlocked = true;
                        self.admin_passcode_input.clear();
                        self.admin_error = None;
                    } else {
                        self.admin_error = Some("Invalid passcode.".to_string());
                    }
                } else if self.admin_passcode_input != self.admin_confirm_input {
                    self.admin_error = Some("Passcodes do not match.".to_string());
                } else {
                    match admin::set_admin_passcode(&self.admin_passcode_input) {
                        Ok(()) => {
                            self.admin_unlocked = true;
                            self.admin_passcode_input.clear();
                            self.admin_confirm_input.clear();
                            self.admin_error = None;
                        }
                        Err(err) => {
                            self.admin_error = Some(err);
                        }
                    }
                }
                Task::none()
            }
            Message::LockAdmin => {
                self.admin_unlocked = false;
                self.admin_revealed = false;
                self.admin_passcode_input.clear();
                self.admin_confirm_input.clear();
                self.admin_error = None;
                self.settings_tab = SettingsSubTab::General;
                Task::none()
            }
            Message::SelectCookiesBrowser(browser) => {
                self.settings.cookies_browser = browser;
                self.settings.save();
                Task::none()
            }
            Message::ExtraArgsChanged(val) => {
                self.settings.extra_ytdlp_args = val;
                Task::none()
            }
            Message::SaveExtraArgs => {
                self.settings.save();
                self.ytdlp_update_status = Some("Saved custom yt-dlp arguments.".to_string());
                Task::none()
            }
            Message::RunYtDlpUpdate => {
                self.ytdlp_update_status = Some("Updating yt-dlp...".to_string());
                Task::perform(
                    updater::update_ytdlp(self.tools.ytdlp_path.clone()),
                    Message::YtDlpUpdated,
                )
            }
            Message::YtDlpUpdated(res) => {
                match res {
                    Ok(msg) => {
                        self.ytdlp_update_status = Some(msg);
                        return Task::perform(ytdlp::discover_tools(), Message::ToolsDiscovered);
                    }
                    Err(err) => {
                        self.ytdlp_update_status = Some(format!("Update failed: {err}"));
                    }
                }
                Task::none()
            }
            Message::ResetSettings => {
                self.settings = AppSettings::default();
                self.settings.save();
                macos::set_app_icon(self.settings.icon.resolved_bytes(self.settings.theme));
                self.ytdlp_update_status = Some("Settings reset to defaults.".to_string());
                Task::none()
            }
            Message::KeyEvent(event) => {
                if let keyboard::Event::KeyPressed { key, modifiers, .. } = event
                    && modifiers.logo()
                    && modifiers.shift()
                    && matches!(key.as_ref(), Key::Character("a" | "A"))
                {
                    self.tab = ActiveTab::Settings;
                    self.admin_revealed = true;
                    self.settings_tab = SettingsSubTab::Admin;
                    self.wave_energy = 0.0;
                    self.last_frame = Some(Instant::now());
                }
                Task::none()
            }
            Message::WindowResized(size) => {
                self.window_size = size;
                Task::none()
            }
            Message::WindowEvent(_id, event) => match event {
                window::Event::Focused => {
                    self.window_focused = true;
                    self.last_frame = Some(Instant::now());
                    if self.url_input.trim().is_empty() && self.typing_target.is_none() {
                        Task::perform(macos::read_clipboard_text(), |text| {
                            Message::ClipboardLoaded { text, auto: true }
                        })
                    } else {
                        Task::none()
                    }
                }
                window::Event::Unfocused => {
                    self.window_focused = false;
                    self.last_frame = Some(Instant::now());
                    Task::none()
                }
                window::Event::FileHovered(_) => {
                    self.is_file_hovered = true;
                    Task::none()
                }
                window::Event::FilesHoveredLeft => {
                    self.is_file_hovered = false;
                    Task::none()
                }
                window::Event::FileDropped(path) => {
                    self.is_file_hovered = false;
                    self.tab = ActiveTab::Downloads;
                    self.last_frame = Some(Instant::now());
                    self.handle_dropped_file(path)
                }
                _ => Task::none(),
            },
            Message::Noop => Task::none(),
        }
    }

    fn start_typing_animation(&mut self, text: String) {
        self.url_input.clear();
        self.typing_progress = 1.0;
        if let Some(first) = text.chars().next() {
            self.url_input.push(first);
        }
        self.typing_target = Some(text);
        self.last_frame = Some(Instant::now());
    }

    fn alloc_id(&mut self) -> u64 {
        let id = self.next_id;
        self.next_id += 1;
        id
    }

    fn handle_dropped_file(&mut self, path: PathBuf) -> Task<Message> {
        if let Ok(content) = std::fs::read_to_string(&path) {
            let urls = extract_urls(&content);
            if !urls.is_empty() {
                return self.enqueue_urls(urls);
            }
        }
        self.banner_message = Some((
            "Drop a .txt/.url file containing http(s) links.".to_string(),
            true,
        ));
        Task::none()
    }

    fn enqueue_urls(&mut self, urls: Vec<String>) -> Task<Message> {
        let Some(ytdlp_path) = self.tools.ytdlp_path.clone() else {
            self.banner_message = Some((
                "Cannot queue downloads: yt-dlp binary was not found.".to_string(),
                true,
            ));
            return Task::none();
        };

        let quality = self.selected_quality;
        let format = self.selected_format;
        let mut tasks = Vec::new();

        for url in urls {
            let placeholder_id = self.alloc_id();
            let mut placeholder = DownloadItem::new(
                placeholder_id,
                url.clone(),
                Some(format!("Resolving {url}")),
                None,
                None,
                quality,
                format,
            );
            placeholder.status = DownloadStatus::Probing;
            self.queue.push(placeholder);

            self.probing_count += 1;
            let bin = ytdlp_path.clone();
            let original_url = url.clone();
            tasks.push(Task::perform(
                async move { ytdlp::probe_url(bin, url).await },
                move |result| Message::Probed {
                    placeholder_id,
                    original_url: original_url.clone(),
                    quality,
                    format,
                    result,
                },
            ));
        }

        Task::batch(tasks)
    }

    fn dispatch_queued(&mut self) -> Task<Message> {
        let Some(ytdlp_path) = self.tools.ytdlp_path.clone() else {
            return Task::none();
        };

        let mut tasks = Vec::new();
        while self.active_handles.len() < self.settings.max_concurrent {
            let next_idx = self
                .queue
                .iter()
                .position(|item| matches!(item.status, DownloadStatus::Queued));
            let Some(idx) = next_idx else {
                break;
            };

            let item = &mut self.queue[idx];
            item.status = DownloadStatus::Downloading {
                percent: item.target_progress * 100.0,
                speed_text: "Starting...".to_string(),
                speed_bps: 0.0,
                eta: "--".to_string(),
                downloaded: "--".to_string(),
                total: "--".to_string(),
            };

            let snapshot = item.clone();
            let id = snapshot.id;
            let settings = self.settings.clone();
            let ytdlp_bin = ytdlp_path.clone();
            let ffmpeg_bin = self.tools.ffmpeg_path.clone();

            let stream = iced::stream::channel(64, async move |mut sender| {
                use iced::futures::SinkExt;
                ytdlp::run_download(ytdlp_bin, ffmpeg_bin, snapshot, settings, |evt| {
                    let _ = sender.try_send(evt);
                })
                .await;
                let _ = sender.flush().await;
            });

            let (task, handle) = Task::stream(stream)
                .map(Message::DownloadUpdate)
                .abortable();
            self.active_handles.insert(id, handle);
            tasks.push(task);
        }

        Task::batch(tasks)
    }

    pub fn view(&self) -> Element<'_, Message> {
        let pal = self.settings.theme.palette();
        let header = self.view_header(pal);

        let body: Element<'_, Message> = match self.tab {
            ActiveTab::Downloads => self.view_downloads_tab(pal),
            ActiveTab::Settings => self.view_settings_tab(pal),
        };

        let base_layout = column![header, body].spacing(14).height(Length::Fill);
        let floating_brand = self.view_floating_brand(pal);

        let mut layers = stack![base_layout, floating_brand];
        if self.restart_prompt {
            layers = layers.push(self.view_restart_prompt(pal));
        }

        container(layers)
            .width(Length::Fill)
            .height(Length::Fill)
            .padding(Padding {
                top: 38.0,
                right: 24.0,
                bottom: 22.0,
                left: 24.0,
            })
            .style(move |_| liquid_backdrop_style(pal))
            .into()
    }

    fn view_brand_badge(&self, pal: ThemePalette) -> Element<'_, Message> {
        button(text("Helium").size(22).color(pal.text_primary))
            .padding([4, 6])
            .style(|_, _| button::Style {
                background: None,
                ..Default::default()
            })
            .on_press(Message::SwitchTab(ActiveTab::Downloads))
            .into()
    }

    /// Floating Helium heading that glides smoothly between centered-above-box and top-left header.
    fn view_floating_brand(&self, pal: ThemePalette) -> Element<'_, Message> {
        let p = self.header_progress.clamp(0.0, 1.0);
        let content_w = (self.window_size.width - 48.0).max(400.0);
        let content_h = (self.window_size.height - 60.0).max(360.0);

        let badge_w = 84.0;
        let start_x = ((content_w - badge_w) * 0.5).max(4.0);
        let start_y = ((content_h * 0.5) - 88.0).max(58.0);

        let end_x = 4.0;
        let end_y = 0.0;

        let cur_x = (start_x + (end_x - start_x) * p).max(0.0);
        let cur_y = (start_y + (end_y - start_y) * p).max(0.0);

        container(self.view_brand_badge(pal))
            .padding(Padding {
                top: cur_y,
                left: cur_x,
                right: 0.0,
                bottom: 0.0,
            })
            .width(Length::Shrink)
            .height(Length::Shrink)
            .into()
    }

    /// Plain, minimal top bar without Liquid Glass container; reserves top-left space for floating Helium.
    fn view_header(&self, pal: ThemePalette) -> Element<'_, Message> {
        let left_spacer = space().width(130).height(34);
        let mut right = row![].spacing(10).align_y(Alignment::Center);

        if self.active_count() > 0 {
            let speed_mbps = self.total_speed_bps() / (1024.0 * 1024.0);
            right = right.push(
                container(
                    text(format!("{speed_mbps:.2} MB/s"))
                        .size(12)
                        .color(pal.accent),
                )
                .padding([5, 11])
                .style(move |_| glass_pill_style(pal)),
            );
        }

        let icon_color = if self.tab == ActiveTab::Settings {
            pal.accent
        } else {
            pal.text_primary.scale_alpha(0.82)
        };
        let gear = svg(svg::Handle::from_memory(GEAR_SVG))
            .width(17)
            .height(17)
            .style(move |_, _| svg::Style {
                color: Some(icon_color),
            });

        let settings_btn = button(gear)
            .padding([7, 9])
            .style(move |_, status| {
                let is_open = self.tab == ActiveTab::Settings;
                if is_open {
                    glass_accent_btn_style(pal, status)
                } else {
                    plain_icon_btn_style(pal, status)
                }
            })
            .on_press(Message::ToggleSettingsTab);

        right = right.push(settings_btn);

        row![left_spacer, space::horizontal(), right]
            .padding([2, 4])
            .align_y(Alignment::Center)
            .into()
    }

    fn view_downloads_tab(&self, pal: ThemePalette) -> Element<'_, Message> {
        let hero = self.view_hero_box(pal);

        if self.queue.is_empty() && self.probing_count == 0 {
            let mut center_col = column![hero]
                .spacing(12)
                .max_width(600.0)
                .align_x(Alignment::Center);
            if let Some(banner) = self.view_banner() {
                center_col = center_col.push(banner);
            }

            return container(center_col)
                .center_x(Length::Fill)
                .center_y(Length::Fill)
                .into();
        }

        let mut active_col = column![container(hero).max_width(680.0)]
            .spacing(14)
            .width(Length::Fill)
            .align_x(Alignment::Center);

        if let Some(banner) = self.view_banner() {
            active_col = active_col.push(container(banner).max_width(680.0));
        }

        let queue_section = column![self.view_queue_toolbar(pal), self.view_queue_list(pal)]
            .spacing(10)
            .max_width(740.0)
            .height(Length::Fill);

        active_col.push(queue_section).into()
    }

    fn view_hero_box(&self, pal: ThemePalette) -> Element<'_, Message> {
        let reveal = self.quality_reveal.clamp(0.0, 1.0);
        let canvas_height = 84.0 + reveal * 46.0;

        let hero_canvas = canvas(HeroPulseCanvas {
            time: self.anim_time,
            wave_phase: self.wave_phase,
            wave_energy: self.wave_energy,
            active_count: self.active_count(),
            total_speed_mbps: self.total_speed_bps() / (1024.0 * 1024.0),
            drop_glow: self.drop_glow,
            is_file_hovered: self.is_file_hovered,
            accent: pal.accent,
            is_light: pal.is_light,
        })
        .width(Length::Fill)
        .height(Length::Fixed(canvas_height));

        let url_field = text_input("Paste link here", &self.url_input)
            .id("helium_url_input")
            .on_input(Message::UrlInputChanged)
            .on_submit(Message::SubmitUrl)
            .padding([12, 16])
            .size(14)
            .style(move |_, status| glass_input_style(pal, status));

        let paste_btn = button(text("Paste").size(13))
            .padding([12, 14])
            .style(move |_, status| glass_btn_style(pal, status))
            .on_press(Message::PasteFromClipboard);

        let submit_label = if self.probing_count > 0 {
            format!("Probing ({})...", self.probing_count)
        } else {
            "Download".to_string()
        };
        let download_btn = button(text(submit_label).size(13))
            .padding([12, 18])
            .style(move |_, status| liquid_primary_btn_style(pal, status))
            .on_press(Message::SubmitUrl);

        let input_row = row![url_field, paste_btn, download_btn]
            .spacing(10)
            .align_y(Alignment::Center);

        // Keep options_row permanently in the Column tree (0px clipped height when hidden)
        // so `text_input` never loses focus when the quality bar opens or closes.
        let mut quality_pills = row![text("Quality:").size(12).color(pal.text_muted)]
            .spacing(5)
            .align_y(Alignment::Center);

        for &q in QualityPreset::ALL {
            let selected = self.selected_quality == q;
            quality_pills = quality_pills.push(
                button(text(q.short_label()).size(11))
                    .padding([5, 8])
                    .style(move |_, status| {
                        if selected {
                            glass_accent_btn_style(pal, status)
                        } else {
                            glass_chip_btn_style(pal, status)
                        }
                    })
                    .on_press(Message::QualitySelected(q)),
            );
        }

        let format_area: Element<'_, Message> = if self.selected_quality.is_audio_only() {
            container(
                text(format!("Audio ({})", self.selected_quality.short_label()))
                    .size(11)
                    .color(pal.accent),
            )
            .padding([5, 9])
            .style(move |_| glass_pill_style(pal))
            .into()
        } else {
            row![
                text("Format:").size(12).color(pal.text_muted),
                pick_list(
                    ContainerFormat::ALL,
                    Some(self.selected_format),
                    Message::FormatSelected,
                )
                .text_size(12)
                .padding([5, 9])
                .style(move |_, status| glass_pick_list_style(pal, status)),
            ]
            .spacing(5)
            .align_y(Alignment::Center)
            .into()
        };

        let options_row = container(
            row![quality_pills, space::horizontal(), format_area]
                .spacing(6)
                .align_y(Alignment::Center),
        )
        .height(Length::Fixed(reveal * 36.0))
        .clip(true);

        let inner = column![input_row, options_row].spacing(10.0 * reveal);

        let foreground = container(inner).padding(18).width(Length::Fill);

        let hero_card = container(stack![hero_canvas, foreground])
            .width(Length::Fill)
            .style(move |_| liquid_hero_card_style(pal));

        mouse_area(hero_card)
            .on_enter(Message::HeroHovered(true))
            .on_exit(Message::HeroHovered(false))
            .into()
    }

    fn view_banner(&self) -> Option<Element<'_, Message>> {
        let (msg, is_warn) = self.banner_message.as_ref()?;
        let color = if *is_warn {
            Color::from_rgb(0.99, 0.72, 0.30)
        } else {
            Color::from_rgb(0.28, 0.88, 0.68)
        };
        let bg = color.scale_alpha(0.14);
        Some(
            container(text(msg).size(12).color(color))
                .width(Length::Fill)
                .padding([8, 14])
                .style(move |_| container::Style {
                    background: Some(Background::Color(bg)),
                    border: Border {
                        color: color.scale_alpha(0.40),
                        width: 1.0,
                        radius: 12.0.into(),
                    },
                    ..Default::default()
                })
                .into(),
        )
    }

    fn view_restart_prompt(&self, pal: ThemePalette) -> Element<'_, Message> {
        let prompt_card = container(
            column![
                text("Restart Recommended")
                    .size(17)
                    .color(pal.text_primary),
                text("A restart may be needed for the new app icon to take full effect across Dock and Finder.")
                    .size(13)
                    .color(pal.text_muted),
                row![
                    space::horizontal(),
                    button(text("Later").size(12))
                        .padding([8, 16])
                        .style(move |_, status| glass_btn_style(pal, status))
                        .on_press(Message::DismissRestartPrompt),
                    button(text("Restart").size(12))
                        .padding([8, 18])
                        .style(move |_, status| liquid_primary_btn_style(pal, status))
                        .on_press(Message::RestartNow),
                ]
                .spacing(10)
                .align_y(Alignment::Center),
            ]
            .spacing(14),
        )
        .padding(22)
        .max_width(430.0)
        .style(move |_| liquid_modal_card_style(pal));

        opaque(
            container(prompt_card)
                .width(Length::Fill)
                .height(Length::Fill)
                .center_x(Length::Fill)
                .center_y(Length::Fill)
                .style(move |_| container::Style {
                    background: Some(Background::Color(pal.scrim_bg)),
                    ..Default::default()
                }),
        )
    }

    /// Dedicated Settings tab rendered inside a centered Liquid Glass card.
    fn view_settings_tab(&self, pal: ThemePalette) -> Element<'_, Message> {
        let mut sub_pills = row![
            button(text("General").size(12))
                .padding([5, 12])
                .style(move |_, status| {
                    if self.settings_tab == SettingsSubTab::General {
                        glass_accent_btn_style(pal, status)
                    } else {
                        glass_chip_btn_style(pal, status)
                    }
                })
                .on_press(Message::SelectSettingsSubTab(SettingsSubTab::General)),
            button(text("About").size(12))
                .padding([5, 12])
                .style(move |_, status| {
                    if self.settings_tab == SettingsSubTab::About {
                        glass_accent_btn_style(pal, status)
                    } else {
                        glass_chip_btn_style(pal, status)
                    }
                })
                .on_press(Message::SelectSettingsSubTab(SettingsSubTab::About)),
        ]
        .spacing(6)
        .align_y(Alignment::Center);

        if self.admin_revealed || self.admin_unlocked {
            sub_pills = sub_pills.push(
                button(text("Admin").size(12))
                    .padding([5, 12])
                    .style(move |_, status| {
                        if self.settings_tab == SettingsSubTab::Admin {
                            glass_accent_btn_style(pal, status)
                        } else {
                            glass_chip_btn_style(pal, status)
                        }
                    })
                    .on_press(Message::SelectSettingsSubTab(SettingsSubTab::Admin)),
            );
        }

        let title_bar = row![
            text("Settings").size(18).color(pal.text_primary),
            space::horizontal(),
            sub_pills,
            button(text("Done").size(12))
                .padding([6, 14])
                .style(move |_, status| glass_accent_btn_style(pal, status))
                .on_press(Message::SwitchTab(ActiveTab::Downloads)),
        ]
        .spacing(10)
        .align_y(Alignment::Center);

        let body_content: Element<'_, Message> = match self.settings_tab {
            SettingsSubTab::General => self.view_settings_general(pal),
            SettingsSubTab::About => self.view_settings_about(pal),
            SettingsSubTab::Admin => self.view_settings_admin(pal),
        };

        let card = container(column![title_bar, body_content].spacing(12))
            .padding(16)
            .max_width(620.0)
            .style(move |_| liquid_glass_card_style(pal));

        container(card)
            .center_x(Length::Fill)
            .center_y(Length::Fill)
            .into()
    }

    fn view_settings_general(&self, pal: ThemePalette) -> Element<'_, Message> {
        let path_text = macos::display_compact_path(&self.settings.output_dir);

        let mut theme_pills = row![].spacing(8);
        for &t in AppTheme::ALL {
            let selected = self.settings.theme == t;
            theme_pills = theme_pills.push(
                button(text(t.to_string()).size(12))
                    .padding([6, 12])
                    .style(move |_, status| {
                        if selected {
                            glass_accent_btn_style(pal, status)
                        } else {
                            glass_chip_btn_style(pal, status)
                        }
                    })
                    .on_press(Message::SelectTheme(t)),
            );
        }

        let theme_section = container(
            column![
                text("Appearance Theme").size(12).color(pal.text_muted),
                theme_pills,
            ]
            .spacing(8),
        )
        .padding(14)
        .width(Length::Fill)
        .style(move |_| glass_inset_section_style(pal));

        let mut icon_rows = [row![].spacing(8), row![].spacing(8), row![].spacing(8)];
        for (idx, &ic) in AppIcon::ALL.iter().enumerate() {
            let selected = self.settings.icon == ic;
            let thumb = image(self.icon_handles.get(ic, self.settings.theme))
                .width(Length::Fixed(20.0))
                .height(Length::Fixed(20.0));
            let btn = button(
                row![thumb, text(ic.to_string()).size(11)]
                    .spacing(6)
                    .align_y(Alignment::Center),
            )
            .padding([6, 10])
            .style(move |_, status| {
                if selected {
                    glass_accent_btn_style(pal, status)
                } else {
                    glass_chip_btn_style(pal, status)
                }
            })
            .on_press(Message::SelectIcon(ic));

            let r = idx / 3;
            let taken = std::mem::replace(&mut icon_rows[r], row![].spacing(8));
            icon_rows[r] = taken.push(btn);
        }
        let [r0, r1, r2] = icon_rows;

        let icon_section = container(
            column![
                text("App Icon").size(12).color(pal.text_muted),
                r0,
                r1,
                r2,
            ]
            .spacing(8),
        )
        .padding(14)
        .width(Length::Fill)
        .style(move |_| glass_inset_section_style(pal));

        let folder_section = container(
            column![
                text("Save Location").size(12).color(pal.text_muted),
                row![
                    container(text(path_text).size(12).color(pal.text_primary))
                        .padding([7, 12])
                        .width(Length::Fill)
                        .style(move |_| glass_pill_style(pal)),
                    button(text("Choose...").size(12))
                        .padding([7, 12])
                        .style(move |_, status| glass_accent_btn_style(pal, status))
                        .on_press(Message::ChooseOutputFolder),
                    button(text("Open").size(12))
                        .padding([7, 12])
                        .style(move |_, status| glass_btn_style(pal, status))
                        .on_press(Message::OpenOutputFolder),
                ]
                .spacing(8)
                .align_y(Alignment::Center),
            ]
            .spacing(8),
        )
        .padding(14)
        .width(Length::Fill)
        .style(move |_| glass_inset_section_style(pal));

        let mut conc_pills = row![].spacing(8);
        for n in 1..=4 {
            let selected = self.settings.max_concurrent == n;
            conc_pills = conc_pills.push(
                button(text(format!("{n}x")).size(12))
                    .padding([6, 14])
                    .style(move |_, status| {
                        if selected {
                            glass_accent_btn_style(pal, status)
                        } else {
                            glass_chip_btn_style(pal, status)
                        }
                    })
                    .on_press(Message::SetMaxConcurrent(n)),
            );
        }

        let concurrency_section = container(
            row![
                text("Concurrent Downloads").size(12).color(pal.text_muted),
                space::horizontal(),
                conc_pills,
            ]
            .align_y(Alignment::Center),
        )
        .padding(14)
        .width(Length::Fill)
        .style(move |_| glass_inset_section_style(pal));

        let processing_section = container(
            column![
                text("Video & Metadata").size(12).color(pal.text_muted),
                toggler(self.settings.apple_compatible_mp4)
                    .label("QuickTime Compatible MP4 (H.264 / AAC)")
                    .on_toggle(Message::ToggleAppleCompatibleMp4)
                    .text_size(12)
                    .size(17),
                toggler(self.settings.embed_thumbnail)
                    .label("Embed Cover Thumbnail")
                    .on_toggle(Message::ToggleEmbedThumbnail)
                    .text_size(12)
                    .size(17),
                toggler(self.settings.embed_metadata)
                    .label("Embed Title & Artist Tags")
                    .on_toggle(Message::ToggleEmbedMetadata)
                    .text_size(12)
                    .size(17),
                toggler(self.settings.download_subtitles)
                    .label("Embed English Subtitles")
                    .on_toggle(Message::ToggleSubtitles)
                    .text_size(12)
                    .size(17),
            ]
            .spacing(10),
        )
        .padding(14)
        .width(Length::Fill)
        .style(move |_| glass_inset_section_style(pal));

        let tools_section = container(
            row![
                status_pill(
                    match &self.tools.ytdlp_version {
                        Some(v) => format!("yt-dlp {v}"),
                        None => "yt-dlp missing".to_string(),
                    },
                    self.tools.ytdlp_path.is_some(),
                ),
                status_pill(
                    match &self.tools.ffmpeg_version {
                        Some(v) => v.clone(),
                        None => "ffmpeg missing".to_string(),
                    },
                    self.tools.ffmpeg_path.is_some(),
                ),
            ]
            .spacing(10),
        )
        .padding(14)
        .width(Length::Fill)
        .style(move |_| glass_inset_section_style(pal));

        scrollable(
            column![
                theme_section,
                icon_section,
                folder_section,
                concurrency_section,
                processing_section,
                tools_section,
            ]
            .spacing(8)
            .padding(Padding {
                top: 0.0,
                right: 6.0,
                bottom: 4.0,
                left: 0.0,
            }),
        )
        .height(Length::Shrink)
        .into()
    }

    fn view_settings_about(&self, pal: ThemePalette) -> Element<'_, Message> {
        let logo = image(self.icon_handles.get(self.settings.icon, self.settings.theme))
            .width(Length::Fixed(52.0))
            .height(Length::Fixed(52.0));

        let version_btn = button(
            text(format!("v{}", updater::APP_VERSION))
                .size(12)
                .color(pal.accent),
        )
        .padding([4, 10])
        .style(move |_, status| glass_chip_btn_style(pal, status))
        .on_press(Message::VersionTapped);

        let hero_about = container(
            row![
                logo,
                column![
                    row![
                        text("Helium Downloader").size(17).color(pal.text_primary),
                        version_btn,
                    ]
                    .spacing(8)
                    .align_y(Alignment::Center),
                    text("Open-source macOS video & playlist downloader powered by Rust, iced, yt-dlp, and ffmpeg.")
                        .size(12)
                        .color(pal.text_muted),
                ]
                .spacing(5),
            ]
            .spacing(14)
            .align_y(Alignment::Center),
        )
        .padding(14)
        .width(Length::Fill)
        .style(move |_| glass_inset_section_style(pal));

        let (update_label, update_color, release_url_opt) = match &self.update_status {
            UpdateStatus::Idle => (
                format!("Current version: v{}", updater::APP_VERSION),
                pal.text_muted,
                None,
            ),
            UpdateStatus::Checking => ("Checking GitHub Releases...".to_string(), pal.accent, None),
            UpdateStatus::UpToDate { current } => (
                format!("You are up to date (v{current})."),
                Color::from_rgb(0.24, 0.86, 0.62),
                None,
            ),
            UpdateStatus::Available {
                latest,
                release_url,
                dmg_url,
                ..
            } => (
                format!("New version available: v{latest}"),
                pal.accent,
                Some(dmg_url.clone().unwrap_or_else(|| release_url.clone())),
            ),
            UpdateStatus::Error(err) => (
                format!("Update check failed: {err}"),
                Color::from_rgb(0.96, 0.68, 0.26),
                None,
            ),
        };

        let mut update_actions = row![
            button(text(if matches!(self.update_status, UpdateStatus::Checking) {
                "Checking..."
            } else {
                "Check for Updates"
            })
            .size(12))
            .padding([7, 14])
            .style(move |_, status| glass_accent_btn_style(pal, status))
            .on_press(Message::CheckForUpdates),
        ]
        .spacing(8);

        if let Some(url) = release_url_opt {
            update_actions = update_actions.push(
                button(text("Download Update").size(12))
                    .padding([7, 14])
                    .style(move |_, status| liquid_primary_btn_style(pal, status))
                    .on_press(Message::OpenExternalUrl(url)),
            );
        }

        let update_section = container(
            column![
                text("Software Update").size(12).color(pal.text_muted),
                text(update_label).size(12).color(update_color),
                update_actions,
            ]
            .spacing(8),
        )
        .padding(14)
        .width(Length::Fill)
        .style(move |_| glass_inset_section_style(pal));

        let links_section = container(
            row![
                container(text("MIT License").size(12).color(pal.text_muted))
                    .padding([6, 12])
                    .style(move |_| glass_pill_style(pal)),
                space::horizontal(),
                button(text("GitHub Repository").size(12))
                    .padding([7, 14])
                    .style(move |_, status| glass_btn_style(pal, status))
                    .on_press(Message::OpenExternalUrl(updater::REPO_URL.to_string())),
            ]
            .align_y(Alignment::Center),
        )
        .padding(14)
        .width(Length::Fill)
        .style(move |_| glass_inset_section_style(pal));

        column![hero_about, update_section, links_section]
            .spacing(10)
            .into()
    }

    fn view_settings_admin(&self, pal: ThemePalette) -> Element<'_, Message> {
        if !self.admin_unlocked {
            let has_key = admin::has_admin_key();
            let title = if has_key {
                "Owner Authentication"
            } else {
                "Create Owner Passcode"
            };
            let hint = if has_key {
                "Enter your local admin passcode to unlock owner controls."
            } else {
                "Set a local passcode (stored hashed on this Mac only—never in the repository)."
            };

            let mut form = column![
                text(title).size(15).color(pal.text_primary),
                text(hint).size(12).color(pal.text_muted),
                text_input("Passcode", &self.admin_passcode_input)
                    .secure(true)
                    .on_input(Message::AdminPasscodeChanged)
                    .on_submit(Message::AdminSubmitAuth)
                    .padding([10, 12])
                    .size(13)
                    .style(move |_, status| glass_input_style(pal, status)),
            ]
            .spacing(10);

            if !has_key {
                form = form.push(
                    text_input("Confirm passcode", &self.admin_confirm_input)
                        .secure(true)
                        .on_input(Message::AdminConfirmChanged)
                        .on_submit(Message::AdminSubmitAuth)
                        .padding([10, 12])
                        .size(13)
                        .style(move |_, status| glass_input_style(pal, status)),
                );
            }

            if let Some(err) = &self.admin_error {
                form = form.push(
                    text(err)
                        .size(12)
                        .color(Color::from_rgb(0.98, 0.44, 0.48)),
                );
            }

            form = form.push(
                row![
                    space::horizontal(),
                    button(text(if has_key { "Unlock" } else { "Set Passcode" }).size(12))
                        .padding([8, 18])
                        .style(move |_, status| liquid_primary_btn_style(pal, status))
                        .on_press(Message::AdminSubmitAuth),
                ],
            );

            return container(form)
                .padding(16)
                .width(Length::Fill)
                .style(move |_| glass_inset_section_style(pal))
                .into();
        }

        let cookies_section = container(
            column![
                text("yt-dlp Overrides").size(12).color(pal.text_muted),
                row![
                    text("Cookies from Browser:")
                        .size(12)
                        .color(pal.text_primary),
                    space::horizontal(),
                    pick_list(
                        CookiesBrowser::ALL,
                        Some(self.settings.cookies_browser),
                        Message::SelectCookiesBrowser,
                    )
                    .text_size(12)
                    .padding([5, 10])
                    .style(move |_, status| glass_pick_list_style(pal, status)),
                ]
                .align_y(Alignment::Center),
                row![
                    text_input(
                        "Extra yt-dlp flags (e.g. --rate-limit 5M)",
                        &self.settings.extra_ytdlp_args,
                    )
                    .on_input(Message::ExtraArgsChanged)
                    .on_submit(Message::SaveExtraArgs)
                    .padding([8, 12])
                    .size(12)
                    .style(move |_, status| glass_input_style(pal, status)),
                    button(text("Save").size(12))
                        .padding([8, 14])
                        .style(move |_, status| glass_accent_btn_style(pal, status))
                        .on_press(Message::SaveExtraArgs),
                ]
                .spacing(8)
                .align_y(Alignment::Center),
            ]
            .spacing(8),
        )
        .padding(12)
        .width(Length::Fill)
        .style(move |_| glass_inset_section_style(pal));

        let release_info = match &self.update_status {
            UpdateStatus::Available {
                latest,
                download_count,
                ..
            } => format!("Latest GitHub Release: v{latest} ({download_count} downloads)"),
            UpdateStatus::UpToDate { current } => format!("Latest GitHub Release: v{current}"),
            _ => "GitHub Release status not checked yet.".to_string(),
        };

        let mut maint_col = column![
            text("Maintenance & Telemetry").size(12).color(pal.text_muted),
            text(release_info).size(12).color(pal.text_primary),
            row![
                button(text("Update yt-dlp").size(12))
                    .padding([7, 12])
                    .style(move |_, status| glass_accent_btn_style(pal, status))
                    .on_press(Message::RunYtDlpUpdate),
                button(text("Check Release API").size(12))
                    .padding([7, 12])
                    .style(move |_, status| glass_btn_style(pal, status))
                    .on_press(Message::CheckForUpdates),
                space::horizontal(),
                button(text("Reset Settings").size(12))
                    .padding([7, 12])
                    .style(move |_, status| glass_danger_btn_style(pal, status))
                    .on_press(Message::ResetSettings),
                button(text("Lock").size(12))
                    .padding([7, 12])
                    .style(move |_, status| glass_btn_style(pal, status))
                    .on_press(Message::LockAdmin),
            ]
            .spacing(8)
            .align_y(Alignment::Center),
        ]
        .spacing(8);

        if let Some(msg) = &self.ytdlp_update_status {
            maint_col = maint_col.push(text(msg).size(11).color(pal.accent));
        }

        let maint_section = container(maint_col)
            .padding(12)
            .width(Length::Fill)
            .style(move |_| glass_inset_section_style(pal));

        let mut log_col = column![text("Recent yt-dlp Logs").size(12).color(pal.text_muted)].spacing(4);
        let logs: Vec<String> = self
            .queue
            .iter()
            .rev()
            .filter_map(|item| {
                item.last_log
                    .as_ref()
                    .map(|l| format!("[#{}] {l}", item.id))
            })
            .take(5)
            .collect();
        if logs.is_empty() {
            log_col = log_col.push(text("No download logs captured yet.").size(11).color(pal.text_muted));
        } else {
            for line in logs {
                log_col = log_col.push(text(line).size(11).color(pal.text_primary));
            }
        }
        let logs_section = container(log_col)
            .padding(12)
            .width(Length::Fill)
            .style(move |_| glass_inset_section_style(pal));

        scrollable(
            column![cookies_section, maint_section, logs_section]
                .spacing(8)
                .padding(Padding {
                    top: 0.0,
                    right: 6.0,
                    bottom: 4.0,
                    left: 0.0,
                }),
        )
        .height(Length::Shrink)
        .into()
    }

    fn view_queue_toolbar(&self, pal: ThemePalette) -> Element<'_, Message> {
        let total = self.queue.len();
        let active = self.active_count();
        let queued = self
            .queue
            .iter()
            .filter(|i| matches!(i.status, DownloadStatus::Queued | DownloadStatus::Paused))
            .count();
        let done = self.queue.iter().filter(|i| i.status.is_finished()).count();

        let summary = row![
            text("Downloads").size(15).color(pal.text_primary),
            container(
                text(format!(
                    "{total} total  •  {active} active  •  {queued} waiting  •  {done} done"
                ))
                .size(11)
                .color(pal.text_muted),
            )
            .padding([4, 10])
            .style(move |_| glass_pill_style(pal)),
        ]
        .spacing(10)
        .align_y(Alignment::Center);

        let mut actions = row![].spacing(8).align_y(Alignment::Center);
        if queued > 0 {
            actions = actions.push(
                button(text("Start All").size(12))
                    .padding([6, 12])
                    .style(move |_, status| glass_accent_btn_style(pal, status))
                    .on_press(Message::StartAllQueued),
            );
        }
        if active > 0 {
            actions = actions.push(
                button(text("Pause Active").size(12))
                    .padding([6, 12])
                    .style(move |_, status| glass_btn_style(pal, status))
                    .on_press(Message::PauseAllActive),
            );
        }
        if done > 0 {
            actions = actions.push(
                button(text("Clear Done").size(12))
                    .padding([6, 12])
                    .style(move |_, status| glass_btn_style(pal, status))
                    .on_press(Message::ClearCompleted),
            );
        }

        row![summary, space::horizontal(), actions]
            .align_y(Alignment::Center)
            .into()
    }

    fn view_queue_list(&self, pal: ThemePalette) -> Element<'_, Message> {
        let mut list_col = column![].spacing(10).width(Length::Fill);
        for item in self.queue.iter().rev() {
            list_col = list_col.push(self.view_download_card(item, pal));
        }

        scrollable(list_col)
            .width(Length::Fill)
            .height(Length::Fill)
            .into()
    }

    fn view_download_card<'a>(
        &'a self,
        item: &'a DownloadItem,
        pal: ThemePalette,
    ) -> Element<'a, Message> {
        let ring = canvas(ProgressRingCanvas {
            time: self.anim_time,
            progress: item.smooth_progress,
            status: item.status.clone(),
            is_light: pal.is_light,
        })
        .width(Length::Fixed(58.0))
        .height(Length::Fixed(58.0));

        let mut meta_parts = Vec::new();
        if let Some(ch) = &item.channel {
            meta_parts.push(ch.clone());
        }
        if let Some(dur) = &item.duration {
            meta_parts.push(dur.clone());
        }
        meta_parts.push(item.quality.short_label().to_string());
        if !item.quality.is_audio_only() {
            meta_parts.push(item.format.to_string());
        }

        let status_line = match &item.status {
            DownloadStatus::Queued => "Queued — waiting for download slot".to_string(),
            DownloadStatus::Probing => "Fetching video metadata...".to_string(),
            DownloadStatus::Downloading {
                percent,
                speed_text,
                eta,
                downloaded,
                total,
                ..
            } => {
                format!("{percent:.1}%  •  {speed_text}  •  ETA {eta}  •  {downloaded} / {total}")
            }
            DownloadStatus::Merging => "Muxing audio + video streams with ffmpeg...".to_string(),
            DownloadStatus::Completed { output_path } => match output_path {
                Some(p) => format!(
                    "Saved: {}",
                    p.file_name()
                        .and_then(|n| n.to_str())
                        .unwrap_or("Completed")
                ),
                None => "Completed".to_string(),
            },
            DownloadStatus::Paused => "Paused".to_string(),
            DownloadStatus::Failed(err) => format!("Failed: {err}"),
        };

        let status_color = match &item.status {
            DownloadStatus::Completed { .. } => Color::from_rgb(0.20, 0.80, 0.56),
            DownloadStatus::Failed(_) => Color::from_rgb(0.95, 0.36, 0.42),
            DownloadStatus::Merging => Color::from_rgb(0.66, 0.50, 0.96),
            DownloadStatus::Downloading { .. } => pal.accent,
            _ => pal.text_muted,
        };

        let bar = progress_bar(0.0..=1.0, item.smooth_progress.clamp(0.0, 1.0))
            .length(Length::Fill)
            .girth(6.0)
            .style(move |_| progress_bar::Style {
                background: Background::Color(if pal.is_light {
                    Color::from_rgba(0.10, 0.16, 0.28, 0.10)
                } else {
                    Color::from_rgba(1.0, 1.0, 1.0, 0.12)
                }),
                bar: Background::Color(match &item.status {
                    DownloadStatus::Completed { .. } => Color::from_rgb(0.24, 0.88, 0.64),
                    DownloadStatus::Failed(_) => Color::from_rgb(0.96, 0.38, 0.44),
                    DownloadStatus::Merging => Color::from_rgb(0.72, 0.56, 1.0),
                    _ => pal.accent,
                }),
                border: Border::default().rounded(4),
            });

        let info_col = column![
            text(&item.title).size(14).color(pal.text_primary),
            text(meta_parts.join("  •  ")).size(11).color(pal.text_muted),
            bar,
            text(status_line).size(12).color(status_color),
        ]
        .spacing(5)
        .width(Length::Fill);

        let wave = canvas(SpeedWaveCanvas {
            samples: item.speed_history.clone(),
            active: matches!(item.status, DownloadStatus::Downloading { .. }),
            completed: item.status.is_finished(),
            time: self.anim_time,
        })
        .width(Length::Fixed(120.0))
        .height(Length::Fixed(34.0));

        let primary_action: Element<'a, Message> = match &item.status {
            DownloadStatus::Downloading { .. }
            | DownloadStatus::Probing
            | DownloadStatus::Merging => button(text("Pause").size(12))
                .padding([5, 10])
                .style(move |_, status| glass_btn_style(pal, status))
                .on_press(Message::PauseItem(item.id))
                .into(),
            DownloadStatus::Paused | DownloadStatus::Queued => button(text("Start").size(12))
                .padding([5, 10])
                .style(move |_, status| glass_accent_btn_style(pal, status))
                .on_press(Message::ResumeItem(item.id))
                .into(),
            DownloadStatus::Failed(_) => button(text("Retry").size(12))
                .padding([5, 10])
                .style(move |_, status| glass_accent_btn_style(pal, status))
                .on_press(Message::RetryItem(item.id))
                .into(),
            DownloadStatus::Completed { output_path } => {
                let target = output_path
                    .clone()
                    .unwrap_or_else(|| self.settings.output_dir.clone());
                button(text("Finder").size(12))
                    .padding([5, 10])
                    .style(move |_, status| glass_emerald_btn_style(pal, status))
                    .on_press(Message::RevealItem(target))
                    .into()
            }
        };

        let copy_btn = button(text("Copy").size(11))
            .padding([5, 8])
            .style(move |_, status| glass_chip_btn_style(pal, status))
            .on_press(Message::CopyUrl(item.url.clone()));

        let remove_btn = button(text("×").size(13))
            .padding([4, 8])
            .style(move |_, status| glass_danger_btn_style(pal, status))
            .on_press(Message::RemoveItem(item.id));

        let right_col = column![
            wave,
            row![primary_action, copy_btn, remove_btn].spacing(6),
        ]
        .spacing(6)
        .align_x(Alignment::End);

        let reveal_alpha = (0.40 + 0.60 * item.card_reveal).clamp(0.0, 1.0);
        let is_active = item.status.is_active();
        container(
            row![ring, info_col, right_col]
                .spacing(14)
                .align_y(Alignment::Center),
        )
        .padding(Padding::from([12, 14]))
        .width(Length::Fill)
        .style(move |_| container::Style {
            background: Some(Background::Gradient(glass_surface_gradient(
                pal,
                reveal_alpha,
            ))),
            border: Border {
                color: if is_active {
                    pal.accent.scale_alpha(0.60)
                } else {
                    pal.border
                },
                width: 1.0,
                radius: 18.0.into(),
            },
            shadow: Shadow {
                color: Color::from_rgba(0.0, 0.0, 0.0, if pal.is_light { 0.10 } else { 0.24 }),
                offset: Vector::new(0.0, 4.0),
                blur_radius: 12.0,
            },
            ..Default::default()
        })
        .into()
    }
}

fn glass_surface_gradient(pal: ThemePalette, alpha_scale: f32) -> Gradient {
    Gradient::Linear(
        gradient::Linear::new(Radians(FRAC_PI_4))
            .add_stop(0.0, pal.glass_top.scale_alpha(alpha_scale))
            .add_stop(1.0, pal.glass_bot.scale_alpha(alpha_scale)),
    )
}

fn liquid_modal_card_style(pal: ThemePalette) -> container::Style {
    container::Style {
        background: Some(Background::Gradient(
            Gradient::Linear(
                gradient::Linear::new(Radians(FRAC_PI_4))
                    .add_stop(
                        0.0,
                        if pal.is_light {
                            Color::from_rgba(1.0, 1.0, 1.0, 0.96)
                        } else {
                            Color::from_rgba(0.18, 0.23, 0.34, 0.95)
                        },
                    )
                    .add_stop(1.0, pal.modal_bg),
            ),
        )),
        border: Border {
            color: pal.border,
            width: 1.2,
            radius: 22.0.into(),
        },
        shadow: Shadow {
            color: Color::from_rgba(0.0, 0.0, 0.0, if pal.is_light { 0.18 } else { 0.45 }),
            offset: Vector::new(0.0, 10.0),
            blur_radius: 24.0,
        },
        ..Default::default()
    }
}

fn glass_accent_gradient(pal: ThemePalette) -> Gradient {
    Gradient::Linear(
        gradient::Linear::new(Radians(FRAC_PI_4))
            .add_stop(0.0, pal.accent)
            .add_stop(1.0, pal.accent_end),
    )
}

fn status_pill<'a>(label: String, ok: bool) -> Element<'a, Message> {
    let color = if ok {
        Color::from_rgb(0.24, 0.86, 0.62)
    } else {
        Color::from_rgb(0.96, 0.68, 0.26)
    };
    container(text(label).size(11).color(color))
        .padding([5, 10])
        .width(Length::Fill)
        .style(move |_| container::Style {
            background: Some(Background::Color(color.scale_alpha(0.14))),
            border: Border {
                color: color.scale_alpha(0.35),
                width: 1.0,
                radius: 999.0.into(),
            },
            ..Default::default()
        })
        .into()
}

fn liquid_backdrop_style(pal: ThemePalette) -> container::Style {
    container::Style {
        background: Some(Background::Gradient(Gradient::Linear(
            gradient::Linear::new(Radians(FRAC_PI_4))
                .add_stop(0.0, pal.backdrop_top)
                .add_stop(0.5, pal.backdrop_mid)
                .add_stop(1.0, pal.backdrop_bot),
        ))),
        ..Default::default()
    }
}

fn liquid_glass_card_style(pal: ThemePalette) -> container::Style {
    container::Style {
        background: Some(Background::Gradient(glass_surface_gradient(pal, 1.0))),
        border: Border {
            color: pal.border,
            width: 1.0,
            radius: 22.0.into(),
        },
        shadow: Shadow {
            color: Color::from_rgba(0.0, 0.0, 0.0, if pal.is_light { 0.12 } else { 0.24 }),
            offset: Vector::new(0.0, 4.0),
            blur_radius: 10.0,
        },
        ..Default::default()
    }
}

fn liquid_hero_card_style(pal: ThemePalette) -> container::Style {
    container::Style {
        background: Some(Background::Gradient(glass_surface_gradient(pal, 1.0))),
        border: Border {
            color: pal.border,
            width: 1.2,
            radius: 24.0.into(),
        },
        shadow: Shadow {
            color: Color::from_rgba(0.0, 0.0, 0.0, if pal.is_light { 0.14 } else { 0.26 }),
            offset: Vector::new(0.0, 6.0),
            blur_radius: 12.0,
        },
        ..Default::default()
    }
}

fn glass_inset_section_style(pal: ThemePalette) -> container::Style {
    container::Style {
        background: Some(Background::Color(if pal.is_light {
            Color::from_rgba(1.0, 1.0, 1.0, 0.62)
        } else {
            Color::from_rgba(1.0, 1.0, 1.0, 0.08)
        })),
        border: Border {
            color: pal.border.scale_alpha(0.65),
            width: 1.0,
            radius: 16.0.into(),
        },
        ..Default::default()
    }
}

fn glass_pill_style(pal: ThemePalette) -> container::Style {
    container::Style {
        background: Some(Background::Color(if pal.is_light {
            Color::from_rgba(1.0, 1.0, 1.0, 0.55)
        } else {
            Color::from_rgba(1.0, 1.0, 1.0, 0.09)
        })),
        border: Border {
            color: pal.border.scale_alpha(0.75),
            width: 1.0,
            radius: 999.0.into(),
        },
        ..Default::default()
    }
}

fn plain_icon_btn_style(pal: ThemePalette, status: button::Status) -> button::Style {
    let bg = match status {
        button::Status::Hovered => Some(Background::Color(if pal.is_light {
            Color::from_rgba(0.0, 0.0, 0.0, 0.07)
        } else {
            Color::from_rgba(1.0, 1.0, 1.0, 0.10)
        })),
        _ => None,
    };
    button::Style {
        background: bg,
        text_color: pal.text_primary,
        border: Border::default().rounded(10),
        ..Default::default()
    }
}

fn liquid_primary_btn_style(pal: ThemePalette, status: button::Status) -> button::Style {
    let g = match status {
        button::Status::Hovered => Gradient::Linear(
            gradient::Linear::new(Radians(FRAC_PI_4))
                .add_stop(0.0, pal.accent)
                .add_stop(1.0, pal.accent),
        ),
        _ => glass_accent_gradient(pal),
    };
    button::Style {
        background: Some(Background::Gradient(g)),
        text_color: if pal.is_light {
            Color::WHITE
        } else {
            Color::from_rgb(0.04, 0.09, 0.16)
        },
        border: Border {
            color: Color::from_rgba(1.0, 1.0, 1.0, 0.55),
            width: 1.0,
            radius: 999.0.into(),
        },
        shadow: Shadow {
            color: pal.accent.scale_alpha(0.32),
            offset: Vector::new(0.0, 3.0),
            blur_radius: 10.0,
        },
        ..Default::default()
    }
}

fn glass_accent_btn_style(pal: ThemePalette, status: button::Status) -> button::Style {
    let alpha = match status {
        button::Status::Hovered => 0.34,
        _ => 0.24,
    };
    button::Style {
        background: Some(Background::Color(pal.accent.scale_alpha(alpha))),
        text_color: if pal.is_light {
            pal.text_primary
        } else {
            Color::WHITE
        },
        border: Border {
            color: pal.accent.scale_alpha(0.62),
            width: 1.0,
            radius: 999.0.into(),
        },
        ..Default::default()
    }
}

fn glass_emerald_btn_style(pal: ThemePalette, status: button::Status) -> button::Style {
    let alpha = match status {
        button::Status::Hovered => 0.30,
        _ => 0.18,
    };
    let green = Color::from_rgb(0.22, 0.88, 0.64);
    button::Style {
        background: Some(Background::Color(green.scale_alpha(alpha))),
        text_color: if pal.is_light {
            Color::from_rgb(0.05, 0.42, 0.28)
        } else {
            Color::from_rgb(0.75, 1.0, 0.90)
        },
        border: Border {
            color: green.scale_alpha(0.55),
            width: 1.0,
            radius: 999.0.into(),
        },
        ..Default::default()
    }
}

fn glass_btn_style(pal: ThemePalette, status: button::Status) -> button::Style {
    let alpha = match status {
        button::Status::Hovered => {
            if pal.is_light { 0.88 } else { 0.24 }
        }
        _ => {
            if pal.is_light { 0.72 } else { 0.15 }
        }
    };
    button::Style {
        background: Some(Background::Color(Color::from_rgba(1.0, 1.0, 1.0, alpha))),
        text_color: pal.text_primary,
        border: Border {
            color: pal.border,
            width: 1.0,
            radius: 999.0.into(),
        },
        ..Default::default()
    }
}

fn glass_chip_btn_style(pal: ThemePalette, status: button::Status) -> button::Style {
    let alpha = match status {
        button::Status::Hovered => {
            if pal.is_light { 0.72 } else { 0.18 }
        }
        _ => {
            if pal.is_light { 0.45 } else { 0.08 }
        }
    };
    button::Style {
        background: Some(Background::Color(Color::from_rgba(1.0, 1.0, 1.0, alpha))),
        text_color: pal.text_primary,
        border: Border {
            color: pal.border.scale_alpha(0.75),
            width: 1.0,
            radius: 9.0.into(),
        },
        ..Default::default()
    }
}

fn glass_danger_btn_style(pal: ThemePalette, status: button::Status) -> button::Style {
    let (bg_alpha, txt) = match status {
        button::Status::Hovered => (0.26, Color::from_rgb(0.98, 0.36, 0.44)),
        _ => (0.08, pal.text_muted),
    };
    button::Style {
        background: Some(Background::Color(Color::from_rgba(0.98, 0.36, 0.44, bg_alpha))),
        text_color: txt,
        border: Border {
            color: pal.border.scale_alpha(0.65),
            width: 1.0,
            radius: 9.0.into(),
        },
        ..Default::default()
    }
}

fn glass_input_style(pal: ThemePalette, status: text_input::Status) -> text_input::Style {
    let border_color = match status {
        text_input::Status::Focused { .. } => pal.accent.scale_alpha(0.85),
        text_input::Status::Hovered => pal.border,
        _ => pal.border.scale_alpha(0.80),
    };
    text_input::Style {
        background: Background::Color(pal.input_bg),
        border: Border {
            color: border_color,
            width: 1.2,
            radius: 12.0.into(),
        },
        icon: pal.text_muted,
        placeholder: pal.text_muted,
        value: pal.text_primary,
        selection: pal.accent.scale_alpha(0.35),
    }
}

fn glass_pick_list_style(pal: ThemePalette, status: pick_list::Status) -> pick_list::Style {
    let border_color = match status {
        pick_list::Status::Hovered | pick_list::Status::Opened { .. } => {
            pal.accent.scale_alpha(0.65)
        }
        _ => pal.border,
    };
    pick_list::Style {
        text_color: pal.text_primary,
        placeholder_color: pal.text_muted,
        handle_color: pal.accent,
        background: Background::Color(if pal.is_light {
            Color::from_rgba(1.0, 1.0, 1.0, 0.65)
        } else {
            Color::from_rgba(1.0, 1.0, 1.0, 0.11)
        }),
        border: Border {
            color: border_color,
            width: 1.0,
            radius: 9.0.into(),
        },
    }
}

//! Pure-Rust software renderer and UI state for the Android NDK shell.
//!
//! Renders Helium's Liquid Glass aesthetic (ambient radial glow, translucent
//! rounded glass cards, preset selector pills, theme toggles, and status badge)
//! directly into an `0x00RRGGBB` pixel buffer for `softbuffer`.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MobileTheme {
    Midnight,
    Dawn,
    Frost,
}

impl MobileTheme {
    pub fn next(self) -> Self {
        match self {
            Self::Midnight => Self::Dawn,
            Self::Dawn => Self::Frost,
            Self::Frost => Self::Midnight,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Midnight => "MIDNIGHT",
            Self::Dawn => "DAWN",
            Self::Frost => "FROST",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MobilePreset {
    BestVideo,
    FullHdMp4,
    AudioMp3,
}

impl MobilePreset {
    pub const ALL: [Self; 3] = [Self::BestVideo, Self::FullHdMp4, Self::AudioMp3];

    pub fn label(self) -> &'static str {
        match self {
            Self::BestVideo => "BEST VIDEO",
            Self::FullHdMp4 => "1080P MP4",
            Self::AudioMp3 => "AUDIO MP3",
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct Rect {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

impl Rect {
    pub fn contains(self, px: f32, py: f32) -> bool {
        px >= self.x && px <= self.x + self.w && py >= self.y && py <= self.y + self.h
    }
}

#[derive(Debug, Clone)]
pub struct ShellState {
    pub theme: MobileTheme,
    pub preset: MobilePreset,
    pub show_notice: bool,
    pub preset_rects: [(MobilePreset, Rect); 3],
    pub theme_btn: Rect,
    pub notice_btn: Rect,
}

impl Default for ShellState {
    fn default() -> Self {
        let zero = Rect {
            x: 0.0,
            y: 0.0,
            w: 0.0,
            h: 0.0,
        };
        Self {
            theme: MobileTheme::Midnight,
            preset: MobilePreset::FullHdMp4,
            show_notice: true,
            preset_rects: [
                (MobilePreset::BestVideo, zero),
                (MobilePreset::FullHdMp4, zero),
                (MobilePreset::AudioMp3, zero),
            ],
            theme_btn: zero,
            notice_btn: zero,
        }
    }
}

impl ShellState {
    /// Handle a tap/click at physical pixel coordinates `(x, y)`.
    /// Returns `true` if UI state changed and requires a redraw.
    pub fn handle_tap(&mut self, x: f32, y: f32) -> bool {
        for (preset, rect) in self.preset_rects {
            if rect.contains(x, y) {
                self.preset = preset;
                return true;
            }
        }
        if self.theme_btn.contains(x, y) {
            self.theme = self.theme.next();
            return true;
        }
        if self.notice_btn.contains(x, y) {
            self.show_notice = !self.show_notice;
            return true;
        }
        false
    }

    pub fn update_layout(&mut self, width: u32, height: u32) {
        let w = width.max(1) as f32;
        let h = height.max(1) as f32;
        let margin = (w * 0.06).clamp(18.0, 48.0);
        let card_w = (w - margin * 2.0).max(160.0);

        // Top bar right-side theme toggle button
        let theme_w = (card_w * 0.34).clamp(110.0, 210.0);
        let top_y = (h * 0.06).clamp(24.0, 72.0);
        self.theme_btn = Rect {
            x: margin + card_w - theme_w,
            y: top_y,
            w: theme_w,
            h: (h * 0.055).clamp(36.0, 64.0),
        };

        // Preset selector row inside hero card
        let preset_y = (h * 0.36).clamp(180.0, h * 0.48);
        let gap = 10.0;
        let pill_w = ((card_w - 36.0 - gap * 2.0) / 3.0).max(60.0);
        let pill_h = (h * 0.055).clamp(38.0, 64.0);
        for (idx, preset) in MobilePreset::ALL.iter().enumerate() {
            self.preset_rects[idx] = (
                *preset,
                Rect {
                    x: margin + 18.0 + idx as f32 * (pill_w + gap),
                    y: preset_y,
                    w: pill_w,
                    h: pill_h,
                },
            );
        }

        // Toggle notice button near bottom card
        self.notice_btn = Rect {
            x: margin,
            y: (h * 0.62).clamp(320.0, h - 180.0),
            w: card_w,
            h: (h * 0.16).clamp(96.0, 200.0),
        };
    }

    /// Render the complete frame into `buf` as `0x00RRGGBB` pixels.
    pub fn render(&mut self, buf: &mut [u32], width: u32, height: u32) {
        if width == 0 || height == 0 || buf.len() < (width as usize * height as usize) {
            return;
        }
        self.update_layout(width, height);
        let pal = ThemeColors::for_theme(self.theme);
        let wf = width as f32;
        let hf = height as f32;

        // 1. Ambient diagonal backdrop with radial cyan/violet orbs
        for py in 0..height {
            let ty = py as f32 / hf;
            for px in 0..width {
                let tx = px as f32 / wf;
                let mut r = lerp(pal.bg_top[0], pal.bg_bottom[0], ty);
                let mut g = lerp(pal.bg_top[1], pal.bg_bottom[1], ty);
                let mut b = lerp(pal.bg_top[2], pal.bg_bottom[2], ty);

                // Top-left cyan/sky orb
                let dx1 = (tx - 0.18) * 1.1;
                let dy1 = (ty - 0.16) * 0.85;
                let orb1 = (1.0 - (dx1 * dx1 + dy1 * dy1).sqrt() * 1.45).max(0.0);
                let glow1 = orb1 * orb1 * 0.34;
                r += pal.orb_primary[0] * glow1;
                g += pal.orb_primary[1] * glow1;
                b += pal.orb_primary[2] * glow1;

                // Bottom-right indigo/violet orb
                let dx2 = (tx - 0.82) * 1.1;
                let dy2 = (ty - 0.78) * 0.85;
                let orb2 = (1.0 - (dx2 * dx2 + dy2 * dy2).sqrt() * 1.35).max(0.0);
                let glow2 = orb2 * orb2 * 0.28;
                r += pal.orb_secondary[0] * glow2;
                g += pal.orb_secondary[1] * glow2;
                b += pal.orb_secondary[2] * glow2;

                buf[(py * width + px) as usize] = pack_rgb(r, g, b);
            }
        }

        let margin = (wf * 0.06).clamp(18.0, 48.0);
        let card_w = (wf - margin * 2.0).max(160.0);
        let top_y = (hf * 0.06).clamp(24.0, 72.0);
        let scale = ((wf / 420.0).clamp(1.0, 2.8)).round().max(1.0) as u32;

        // 2. Top header bar
        draw_text(
            buf,
            width,
            height,
            margin as i32,
            (top_y + 8.0) as i32,
            scale + 1,
            "HELIUM",
            pal.text_primary,
        );
        draw_text(
            buf,
            width,
            height,
            margin as i32,
            (top_y + 8.0) as i32 + (scale as i32 + 1) * 9,
            scale,
            "ANDROID NDK SHELL",
            pal.accent,
        );

        // Theme button
        draw_glass_rect(buf, width, height, self.theme_btn, 16.0, pal.chip_bg, 0.78, pal.border);
        draw_text_centered(
            buf,
            width,
            height,
            self.theme_btn,
            scale,
            self.theme.label(),
            pal.text_primary,
        );

        // 3. Main Liquid Glass hero card
        let hero_rect = Rect {
            x: margin,
            y: (hf * 0.19).clamp(110.0, hf * 0.24),
            w: card_w,
            h: (hf * 0.36).clamp(200.0, 420.0),
        };
        draw_glass_rect(buf, width, height, hero_rect, 24.0, pal.card_bg, 0.74, pal.border);

        draw_text(
            buf,
            width,
            height,
            (hero_rect.x + 20.0) as i32,
            (hero_rect.y + 22.0) as i32,
            scale,
            "QUALITY PRESET",
            pal.text_muted,
        );

        // Fake URL bar preview inside hero card
        let url_bar = Rect {
            x: hero_rect.x + 18.0,
            y: hero_rect.y + 54.0,
            w: hero_rect.w - 36.0,
            h: (hf * 0.06).clamp(40.0, 68.0),
        };
        draw_glass_rect(buf, width, height, url_bar, 14.0, pal.input_bg, 0.85, pal.border);
        draw_text_centered(
            buf,
            width,
            height,
            url_bar,
            scale,
            "PASTE VIDEO OR PLAYLIST URL",
            pal.text_muted,
        );

        // Preset selector pills
        for (preset, rect) in self.preset_rects {
            let selected = preset == self.preset;
            let fill = if selected { pal.accent } else { pal.chip_bg };
            let text_col = if selected { pal.on_accent } else { pal.text_primary };
            draw_glass_rect(buf, width, height, rect, 14.0, fill, if selected { 0.92 } else { 0.72 }, pal.border);
            draw_text_centered(buf, width, height, rect, scale, preset.label(), text_col);
        }

        // Active engine note below preset pills
        draw_text(
            buf,
            width,
            height,
            (hero_rect.x + 20.0) as i32,
            (self.preset_rects[0].1.y + self.preset_rects[0].1.h + 22.0) as i32,
            scale,
            match self.preset {
                MobilePreset::BestVideo => "SELECTED: BEST VIDEO + AUDIO",
                MobilePreset::FullHdMp4 => "SELECTED: 1080P MP4 COMPATIBLE",
                MobilePreset::AudioMp3 => "SELECTED: AUDIO EXTRACT MP3",
            },
            pal.text_primary,
        );

        // 4. NDK capability disclosure card
        draw_glass_rect(buf, width, height, self.notice_btn, 22.0, pal.card_bg, 0.76, pal.accent);
        let pad_x = (self.notice_btn.x + 20.0) as i32;
        let pad_y = (self.notice_btn.y + 20.0) as i32;
        draw_text(
            buf,
            width,
            height,
            pad_x,
            pad_y,
            scale,
            "NATIVE RUST SHELL STATUS",
            pal.accent,
        );
        if self.show_notice {
            draw_text(
                buf,
                width,
                height,
                pad_x,
                pad_y + (scale as i32) * 14,
                scale,
                "RENDERING VIA ANDROID NATIVEACTIVITY + SOFTBUFFER",
                pal.text_primary,
            );
            draw_text(
                buf,
                width,
                height,
                pad_x,
                pad_y + (scale as i32) * 26,
                scale,
                "YT-DLP + FFMPEG REQUIRE PYTHON JNI OR DESKTOP BUILD",
                pal.text_muted,
            );
        } else {
            draw_text(
                buf,
                width,
                height,
                pad_x,
                pad_y + (scale as i32) * 16,
                scale,
                "TAP CARD TO EXPAND ENGINE DETAILS",
                pal.text_muted,
            );
        }
    }
}

struct ThemeColors {
    bg_top: [f32; 3],
    bg_bottom: [f32; 3],
    orb_primary: [f32; 3],
    orb_secondary: [f32; 3],
    card_bg: [f32; 3],
    input_bg: [f32; 3],
    chip_bg: [f32; 3],
    border: [f32; 3],
    accent: [f32; 3],
    on_accent: [f32; 3],
    text_primary: [f32; 3],
    text_muted: [f32; 3],
}

impl ThemeColors {
    fn for_theme(theme: MobileTheme) -> Self {
        match theme {
            MobileTheme::Midnight => Self {
                bg_top: [11.0, 16.0, 29.0],
                bg_bottom: [19.0, 26.0, 44.0],
                orb_primary: [65.0, 184.0, 255.0],
                orb_secondary: [130.0, 108.0, 255.0],
                card_bg: [25.0, 34.0, 56.0],
                input_bg: [17.0, 24.0, 41.0],
                chip_bg: [34.0, 45.0, 72.0],
                border: [110.0, 145.0, 210.0],
                accent: [76.0, 194.0, 255.0],
                on_accent: [12.0, 20.0, 34.0],
                text_primary: [242.0, 247.0, 255.0],
                text_muted: [158.0, 174.0, 204.0],
            },
            MobileTheme::Dawn => Self {
                bg_top: [30.0, 21.0, 44.0],
                bg_bottom: [52.0, 31.0, 58.0],
                orb_primary: [255.0, 148.0, 114.0],
                orb_secondary: [164.0, 112.0, 255.0],
                card_bg: [48.0, 35.0, 68.0],
                input_bg: [35.0, 25.0, 52.0],
                chip_bg: [64.0, 47.0, 88.0],
                border: [220.0, 160.0, 195.0],
                accent: [255.0, 168.0, 128.0],
                on_accent: [34.0, 20.0, 42.0],
                text_primary: [255.0, 245.0, 248.0],
                text_muted: [204.0, 180.0, 210.0],
            },
            MobileTheme::Frost => Self {
                bg_top: [228.0, 237.0, 248.0],
                bg_bottom: [208.0, 222.0, 240.0],
                orb_primary: [90.0, 175.0, 255.0],
                orb_secondary: [130.0, 145.0, 255.0],
                card_bg: [248.0, 251.0, 255.0],
                input_bg: [232.0, 240.0, 250.0],
                chip_bg: [221.0, 232.0, 246.0],
                border: [148.0, 176.0, 212.0],
                accent: [24.0, 118.0, 235.0],
                on_accent: [255.0, 255.0, 255.0],
                text_primary: [20.0, 32.0, 52.0],
                text_muted: [88.0, 108.0, 138.0],
            },
        }
    }
}

fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t.clamp(0.0, 1.0)
}

fn pack_rgb(r: f32, g: f32, b: f32) -> u32 {
    let ri = r.clamp(0.0, 255.0) as u32;
    let gi = g.clamp(0.0, 255.0) as u32;
    let bi = b.clamp(0.0, 255.0) as u32;
    (ri << 16) | (gi << 8) | bi
}

fn blend_pixel(dst: u32, src: [f32; 3], alpha: f32) -> u32 {
    let a = alpha.clamp(0.0, 1.0);
    let dr = ((dst >> 16) & 0xFF) as f32;
    let dg = ((dst >> 8) & 0xFF) as f32;
    let db = (dst & 0xFF) as f32;
    pack_rgb(lerp(dr, src[0], a), lerp(dg, src[1], a), lerp(db, src[2], a))
}

/// Draw an anti-aliased Liquid Glass rounded rectangle with a subtle top highlight border.
fn draw_glass_rect(
    buf: &mut [u32],
    width: u32,
    height: u32,
    rect: Rect,
    radius: f32,
    fill: [f32; 3],
    fill_alpha: f32,
    border: [f32; 3],
) {
    let x0 = (rect.x.floor() as i32 - 2).max(0);
    let y0 = (rect.y.floor() as i32 - 2).max(0);
    let x1 = ((rect.x + rect.w).ceil() as i32 + 2).min(width as i32);
    let y1 = ((rect.y + rect.h).ceil() as i32 + 2).min(height as i32);

    let cx = rect.x + rect.w * 0.5;
    let cy = rect.y + rect.h * 0.5;
    let hx = (rect.w * 0.5 - radius).max(0.0);
    let hy = (rect.h * 0.5 - radius).max(0.0);

    for py in y0..y1 {
        for px in x0..x1 {
            let qx = (px as f32 + 0.5 - cx).abs() - hx;
            let qy = (py as f32 + 0.5 - cy).abs() - hy;
            let dist = (qx.max(0.0).powi(2) + qy.max(0.0).powi(2)).sqrt() + qx.max(qy).min(0.0) - radius;

            let coverage = (0.5 - dist).clamp(0.0, 1.0);
            if coverage <= 0.0 {
                continue;
            }
            let idx = (py as u32 * width + px as u32) as usize;
            let mut pixel = blend_pixel(buf[idx], fill, fill_alpha * coverage);

            // Crisp 1.4px inner glass rim highlight
            if dist > -1.4 {
                let rim_alpha = (1.0 - (dist + 0.7).abs() / 0.85).clamp(0.0, 1.0) * 0.42;
                pixel = blend_pixel(pixel, border, rim_alpha);
            }
            buf[idx] = pixel;
        }
    }
}

fn draw_text_centered(
    buf: &mut [u32],
    width: u32,
    height: u32,
    rect: Rect,
    scale: u32,
    text: &str,
    color: [f32; 3],
) {
    let text_w = (text.chars().count() as f32) * (6.0 * scale as f32);
    let text_h = 7.0 * scale as f32;
    let x = (rect.x + (rect.w - text_w) * 0.5) as i32;
    let y = (rect.y + (rect.h - text_h) * 0.5) as i32;
    draw_text(buf, width, height, x, y, scale, text, color);
}

fn draw_text(
    buf: &mut [u32],
    width: u32,
    height: u32,
    x: i32,
    y: i32,
    scale: u32,
    text: &str,
    color: [f32; 3],
) {
    let step = (6 * scale) as i32;
    for (idx, ch) in text.chars().enumerate() {
        let rows = glyph_5x7(ch.to_ascii_uppercase());
        let gx = x + idx as i32 * step;
        for (ry, row_bits) in rows.iter().enumerate() {
            for rx in 0..5 {
                if (row_bits >> (4 - rx)) & 1 == 1 {
                    for sy in 0..scale {
                        for sx in 0..scale {
                            let px = gx + rx * scale as i32 + sx as i32;
                            let py = y + ry as i32 * scale as i32 + sy as i32;
                            if px >= 0 && py >= 0 && px < width as i32 && py < height as i32 {
                                let p_idx = (py as u32 * width + px as u32) as usize;
                                buf[p_idx] = pack_rgb(color[0], color[1], color[2]);
                            }
                        }
                    }
                }
            }
        }
    }
}

/// Minimal built-in 5x7 uppercase bitmap font (no external `.ttf` file required).
fn glyph_5x7(ch: char) -> [u8; 7] {
    match ch {
        'A' => [0b01110, 0b10001, 0b10001, 0b11111, 0b10001, 0b10001, 0b10001],
        'B' => [0b11110, 0b10001, 0b10001, 0b11110, 0b10001, 0b10001, 0b11110],
        'C' => [0b01110, 0b10001, 0b10000, 0b10000, 0b10000, 0b10001, 0b01110],
        'D' => [0b11100, 0b10010, 0b10001, 0b10001, 0b10001, 0b10010, 0b11100],
        'E' => [0b11111, 0b10000, 0b10000, 0b11110, 0b10000, 0b10000, 0b11111],
        'F' => [0b11111, 0b10000, 0b10000, 0b11110, 0b10000, 0b10000, 0b10000],
        'G' => [0b01110, 0b10001, 0b10000, 0b10111, 0b10001, 0b10001, 0b01110],
        'H' => [0b10001, 0b10001, 0b10001, 0b11111, 0b10001, 0b10001, 0b10001],
        'I' => [0b01110, 0b00100, 0b00100, 0b00100, 0b00100, 0b00100, 0b01110],
        'J' => [0b00111, 0b00010, 0b00010, 0b00010, 0b10010, 0b10010, 0b01100],
        'K' => [0b10001, 0b10010, 0b10100, 0b11000, 0b10100, 0b10010, 0b10001],
        'L' => [0b10000, 0b10000, 0b10000, 0b10000, 0b10000, 0b10000, 0b11111],
        'M' => [0b10001, 0b11011, 0b10101, 0b10101, 0b10001, 0b10001, 0b10001],
        'N' => [0b10001, 0b11001, 0b10101, 0b10011, 0b10001, 0b10001, 0b10001],
        'O' => [0b01110, 0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b01110],
        'P' => [0b11110, 0b10001, 0b10001, 0b11110, 0b10000, 0b10000, 0b10000],
        'Q' => [0b01110, 0b10001, 0b10001, 0b10001, 0b10101, 0b10010, 0b01101],
        'R' => [0b11110, 0b10001, 0b10001, 0b11110, 0b10100, 0b10010, 0b10001],
        'S' => [0b01111, 0b10000, 0b10000, 0b01110, 0b00001, 0b00001, 0b11110],
        'T' => [0b11111, 0b00100, 0b00100, 0b00100, 0b00100, 0b00100, 0b00100],
        'U' => [0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b01110],
        'V' => [0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b01010, 0b00100],
        'W' => [0b10001, 0b10001, 0b10001, 0b10101, 0b10101, 0b11011, 0b10001],
        'X' => [0b10001, 0b10001, 0b01010, 0b00100, 0b01010, 0b10001, 0b10001],
        'Y' => [0b10001, 0b10001, 0b01010, 0b00100, 0b00100, 0b00100, 0b00100],
        'Z' => [0b11111, 0b00001, 0b00010, 0b00100, 0b01000, 0b10000, 0b11111],
        '0' => [0b01110, 0b10011, 0b10101, 0b10101, 0b11001, 0b10001, 0b01110],
        '1' => [0b00100, 0b01100, 0b00100, 0b00100, 0b00100, 0b00100, 0b01110],
        '2' => [0b01110, 0b10001, 0b00001, 0b00110, 0b01000, 0b10000, 0b11111],
        '3' => [0b11110, 0b00001, 0b00001, 0b01110, 0b00001, 0b00001, 0b11110],
        '4' => [0b00010, 0b00110, 0b01010, 0b10010, 0b11111, 0b00010, 0b00010],
        '5' => [0b11111, 0b10000, 0b11110, 0b00001, 0b00001, 0b10001, 0b01110],
        '6' => [0b01110, 0b10000, 0b10000, 0b11110, 0b10001, 0b10001, 0b01110],
        '7' => [0b11111, 0b00001, 0b00010, 0b00100, 0b01000, 0b01000, 0b01000],
        '8' => [0b01110, 0b10001, 0b10001, 0b01110, 0b10001, 0b10001, 0b01110],
        '9' => [0b01110, 0b10001, 0b10001, 0b01111, 0b00001, 0b00001, 0b01110],
        '+' => [0b00000, 0b00100, 0b00100, 0b11111, 0b00100, 0b00100, 0b00000],
        '-' => [0b00000, 0b00000, 0b00000, 0b11111, 0b00000, 0b00000, 0b00000],
        ':' => [0b00000, 0b00100, 0b00100, 0b00000, 0b00100, 0b00100, 0b00000],
        '/' => [0b00001, 0b00010, 0b00010, 0b00100, 0b01000, 0b01000, 0b10000],
        _ => [0b00000; 7],
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shell_renders_and_handles_taps() {
        let mut state = ShellState::default();
        let mut buf = vec![0u32; 420 * 800];
        state.render(&mut buf, 420, 800);

        // Tap AudioMp3 preset pill center
        let mp3_rect = state.preset_rects[2].1;
        assert!(state.handle_tap(mp3_rect.x + 10.0, mp3_rect.y + 10.0));
        assert_eq!(state.preset, MobilePreset::AudioMp3);

        // Tap theme button cycles Midnight -> Dawn
        assert!(state.handle_tap(state.theme_btn.x + 8.0, state.theme_btn.y + 8.0));
        assert_eq!(state.theme, MobileTheme::Dawn);
    }
}

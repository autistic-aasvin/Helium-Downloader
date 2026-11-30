use crate::model::DownloadStatus;
use iced::mouse;
use iced::widget::canvas::{self, Frame, Path, Stroke, Text};
use iced::{Color, Point, Radians, Rectangle, Renderer, Size, Theme, alignment};
use std::collections::VecDeque;
use std::f32::consts::{FRAC_PI_2, PI, TAU};

/// Advance a critically-damped-style spring one step (`dt` in seconds).
pub fn step_spring(
    value: &mut f32,
    velocity: &mut f32,
    target: f32,
    stiffness: f32,
    damping: f32,
    dt: f32,
) {
    let dt = dt.clamp(0.001, 0.05);
    let force = (target - *value) * stiffness;
    let accel = force - *velocity * damping;
    *velocity += accel * dt;
    *value += *velocity * dt;
    if (*value - target).abs() < 0.0005 && velocity.abs() < 0.001 {
        *value = target;
        *velocity = 0.0;
    }
}

/// Smooth exponential approach for non-overshooting UI transitions.
pub fn lerp_exp(current: f32, target: f32, speed: f32, dt: f32) -> f32 {
    let alpha = 1.0 - (-speed * dt.clamp(0.001, 0.05)).exp();
    current + (target - current) * alpha
}

/// Interactive animated Liquid Glass hero dropzone & wave visualizer.
#[derive(Debug, Clone)]
pub struct HeroPulseCanvas {
    pub time: f32,
    pub wave_phase: f32,
    pub wave_energy: f32,
    pub active_count: usize,
    pub total_speed_mbps: f32,
    pub drop_glow: f32,
    pub is_file_hovered: bool,
    pub accent: Color,
    pub is_light: bool,
}

#[derive(Debug)]
pub struct HeroCanvasState {
    pub ripple_start_time: f32,
    pub ripple_origin: Option<Point>,
    pub last_hover: bool,
}

impl Default for HeroCanvasState {
    fn default() -> Self {
        Self {
            ripple_start_time: -10.0,
            ripple_origin: None,
            last_hover: false,
        }
    }
}

impl<Message> canvas::Program<Message> for HeroPulseCanvas {
    type State = HeroCanvasState;

    fn update(
        &self,
        state: &mut Self::State,
        event: &canvas::Event,
        bounds: Rectangle,
        cursor: mouse::Cursor,
    ) -> Option<canvas::Action<Message>> {
        let hovered = cursor.is_over(bounds);
        if hovered != state.last_hover {
            state.last_hover = hovered;
            if hovered {
                state.ripple_start_time = self.time;
                state.ripple_origin = cursor.position_in(bounds);
            }
            return Some(canvas::Action::request_redraw());
        }
        match event {
            canvas::Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)) if hovered => {
                state.ripple_start_time = self.time;
                state.ripple_origin = cursor.position_in(bounds);
                Some(canvas::Action::request_redraw())
            }
            _ => None,
        }
    }

    fn draw(
        &self,
        state: &Self::State,
        renderer: &Renderer,
        _theme: &Theme,
        bounds: Rectangle,
        cursor: mouse::Cursor,
    ) -> Vec<canvas::Geometry> {
        let mut frame = Frame::new(renderer, bounds.size());
        let w = bounds.width;
        let h = bounds.height;
        let cursor_pos = cursor.position_in(bounds);

        // Batch all background dots into at most 2 Path objects (zero per-dot draw call overhead).
        let spacing = 42.0;
        let cols = (w / spacing).ceil() as i32;
        let rows = (h / spacing).ceil() as i32;

        let base_dots = Path::new(|b| {
            for r in 1..rows {
                for c in 1..cols {
                    let pt = Point::new(c as f32 * spacing, r as f32 * spacing);
                    let near = cursor_pos.is_some_and(|cp| {
                        let dx = pt.x - cp.x;
                        let dy = pt.y - cp.y;
                        dx * dx + dy * dy < 120.0 * 120.0
                    });
                    if !near {
                        b.circle(pt, 1.15);
                    }
                }
            }
        });
        frame.fill(
            &base_dots,
            if self.is_file_hovered {
                Color::from_rgba(0.30, 0.92, 0.74, 0.16)
            } else if self.is_light {
                self.accent.scale_alpha(0.14)
            } else {
                Color::from_rgba(0.70, 0.86, 1.0, 0.08)
            },
        );

        if let Some(cp) = cursor_pos {
            let lit_dots = Path::new(|b| {
                for r in 1..rows {
                    for c in 1..cols {
                        let pt = Point::new(c as f32 * spacing, r as f32 * spacing);
                        let dx = pt.x - cp.x;
                        let dy = pt.y - cp.y;
                        let d2 = dx * dx + dy * dy;
                        if d2 < 120.0 * 120.0 {
                            let boost = 1.0 - d2.sqrt() / 120.0;
                            b.circle(pt, 1.2 + boost * 1.6);
                        }
                    }
                }
            });
            frame.fill(
                &lit_dots,
                if self.is_file_hovered {
                    Color::from_rgba(0.32, 0.96, 0.78, 0.45)
                } else {
                    self.accent.scale_alpha(0.38)
                },
            );

            // Soft cursor spotlight ring
            let ring_outer = Path::circle(cp, 46.0 + (self.time * 2.2).sin() * 3.0);
            frame.stroke(
                &ring_outer,
                Stroke::default()
                    .with_color(self.accent.scale_alpha(0.18))
                    .with_width(1.2),
            );
        }

        // Flowing liquid-glass energy ribbons that smoothly slow to a rest when idle/unfocused.
        let energy_scale = 0.25 + 0.75 * self.wave_energy.clamp(0.0, 1.0);
        let activity_boost = if self.active_count > 0 {
            (0.45 + (self.total_speed_mbps * 0.08).min(0.85)).min(1.25)
        } else {
            (0.18 + self.drop_glow * 0.35) * energy_scale
        };

        let layers = [
            (0.0_f32, 1.0_f32, self.accent.scale_alpha(0.32), 2.0),
            (1.4_f32, 1.35_f32, Color::from_rgba(0.60, 0.52, 0.98, 0.22), 1.6),
            (2.7_f32, 0.75_f32, Color::from_rgba(0.24, 0.88, 0.74, 0.24), 1.5),
        ];

        let steps = 36usize;
        for (phase_offset, freq_mult, color, stroke_w) in layers {
            let path = Path::new(|builder| {
                for i in 0..=steps {
                    let t = i as f32 / steps as f32;
                    let x = t * w;
                    let envelope = (t * PI).sin();
                    let wave1 =
                        (t * TAU * 1.7 * freq_mult + self.wave_phase + phase_offset).sin();
                    let wave2 =
                        (t * TAU * 3.2 * freq_mult - self.wave_phase * 0.6 + phase_offset).cos()
                            * 0.4;
                    let amp = (5.0 + activity_boost * 13.0) * envelope;
                    let y = h * 0.80 + (wave1 + wave2) * amp;
                    let p = Point::new(x, y);
                    if i == 0 {
                        builder.move_to(p);
                    } else {
                        builder.line_to(p);
                    }
                }
            });
            frame.stroke(&path, Stroke::default().with_color(color).with_width(stroke_w));
        }

        // Expanding click/hover ripple ring
        let ripple_age = self.time - state.ripple_start_time;
        let ripple_phase = if (0.0..0.65).contains(&ripple_age) {
            1.0 - ripple_age / 0.65
        } else {
            0.0
        };
        if ripple_phase > 0.01
            && let Some(origin) = state.ripple_origin
        {
            let r = 16.0 + (1.0 - ripple_phase) * 120.0;
            frame.stroke(
                &Path::circle(origin, r),
                Stroke::default()
                    .with_color(Color::from_rgba(0.45, 0.88, 1.0, ripple_phase * 0.38))
                    .with_width(1.8),
            );
        }

        // File-drag drop highlight border
        if self.drop_glow > 0.02 || ripple_phase > 0.02 {
            let glow = self.drop_glow.max(ripple_phase * 0.35);
            let inset = 6.0;
            let border = Path::rounded_rectangle(
                Point::new(inset, inset),
                Size::new((w - inset * 2.0).max(1.0), (h - inset * 2.0).max(1.0)),
                16.0.into(),
            );
            frame.stroke(
                &border,
                Stroke::default()
                    .with_color(Color::from_rgba(0.32, 0.94, 0.76, glow * 0.7))
                    .with_width(1.8 + glow * 1.2),
            );
        }

        vec![frame.into_geometry()]
    }

    fn mouse_interaction(
        &self,
        _state: &Self::State,
        bounds: Rectangle,
        cursor: mouse::Cursor,
    ) -> mouse::Interaction {
        if cursor.is_over(bounds) {
            mouse::Interaction::Pointer
        } else {
            mouse::Interaction::default()
        }
    }
}

/// Circular animated progress / status ring for each download card.
#[derive(Debug, Clone)]
pub struct ProgressRingCanvas {
    pub time: f32,
    pub progress: f32,
    pub status: DownloadStatus,
    pub is_light: bool,
}

impl<Message> canvas::Program<Message> for ProgressRingCanvas {
    type State = ();

    fn draw(
        &self,
        _state: &Self::State,
        renderer: &Renderer,
        _theme: &Theme,
        bounds: Rectangle,
        _cursor: mouse::Cursor,
    ) -> Vec<canvas::Geometry> {
        let mut frame = Frame::new(renderer, bounds.size());
        let center = frame.center();
        let radius = (bounds.width.min(bounds.height) * 0.5 - 5.0).max(8.0);

        let track = Path::circle(center, radius);
        frame.stroke(
            &track,
            Stroke::default()
                .with_color(if self.is_light {
                    Color::from_rgba(0.10, 0.15, 0.25, 0.14)
                } else {
                    Color::from_rgba(1.0, 1.0, 1.0, 0.14)
                })
                .with_width(4.0),
        );

        let (accent, label) = match &self.status {
            DownloadStatus::Queued => (Color::from_rgb(0.62, 0.72, 0.86), "WAIT".to_string()),
            DownloadStatus::Probing => {
                let start = self.time * 4.0;
                let arc = Path::new(|b| {
                    b.arc(canvas::path::Arc {
                        center,
                        radius,
                        start_angle: Radians(start),
                        end_angle: Radians(start + PI * 1.15),
                    });
                });
                frame.stroke(
                    &arc,
                    Stroke::default()
                        .with_color(Color::from_rgb(0.45, 0.84, 1.0))
                        .with_width(4.0)
                        .with_line_cap(canvas::LineCap::Round),
                );
                (Color::from_rgb(0.55, 0.88, 1.0), "INFO".to_string())
            }
            DownloadStatus::Downloading { .. } => {
                let clamped = self.progress.clamp(0.0, 1.0);
                let color = Color::from_rgba(0.38, 0.86, 1.0, 0.96);

                if clamped > 0.005 {
                    let start = -FRAC_PI_2;
                    let end = start + clamped * TAU;
                    let halo = Path::new(|b| {
                        b.arc(canvas::path::Arc {
                            center,
                            radius,
                            start_angle: Radians(start),
                            end_angle: Radians(end),
                        });
                    });
                    frame.stroke(
                        &halo,
                        Stroke::default()
                            .with_color(Color::from_rgba(0.38, 0.86, 1.0, 0.24))
                            .with_width(8.0)
                            .with_line_cap(canvas::LineCap::Round),
                    );
                    frame.stroke(
                        &halo,
                        Stroke::default()
                            .with_color(color)
                            .with_width(4.0)
                            .with_line_cap(canvas::LineCap::Round),
                    );
                }

                (
                    if self.is_light {
                        Color::from_rgb(0.08, 0.14, 0.24)
                    } else {
                        Color::from_rgb(0.92, 0.98, 1.0)
                    },
                    format!("{:.0}%", clamped * 100.0),
                )
            }
            DownloadStatus::Merging => {
                let start = self.time * 5.2;
                let arc = Path::new(|b| {
                    b.arc(canvas::path::Arc {
                        center,
                        radius,
                        start_angle: Radians(start),
                        end_angle: Radians(start + PI * 1.4),
                    });
                });
                frame.stroke(
                    &arc,
                    Stroke::default()
                        .with_color(Color::from_rgb(0.76, 0.62, 1.0))
                        .with_width(4.0)
                        .with_line_cap(canvas::LineCap::Round),
                );
                (Color::from_rgb(0.86, 0.78, 1.0), "MUX".to_string())
            }
            DownloadStatus::Completed { .. } => {
                let ring = Path::circle(center, radius);
                let green = Color::from_rgb(0.28, 0.92, 0.68);
                frame.stroke(&ring, Stroke::default().with_color(green).with_width(4.0));
                (green, "DONE".to_string())
            }
            DownloadStatus::Paused => {
                let color = Color::from_rgb(0.96, 0.76, 0.36);
                if self.progress > 0.01 {
                    let start = -FRAC_PI_2;
                    let end = start + self.progress.clamp(0.0, 1.0) * TAU;
                    let arc = Path::new(|b| {
                        b.arc(canvas::path::Arc {
                            center,
                            radius,
                            start_angle: Radians(start),
                            end_angle: Radians(end),
                        });
                    });
                    frame.stroke(
                        &arc,
                        Stroke::default()
                            .with_color(color)
                            .with_width(4.0)
                            .with_line_cap(canvas::LineCap::Round),
                    );
                }
                (color, "HOLD".to_string())
            }
            DownloadStatus::Failed(_) => {
                let red = Color::from_rgb(0.98, 0.42, 0.48);
                let ring = Path::circle(center, radius);
                frame.stroke(&ring, Stroke::default().with_color(red).with_width(4.0));
                (red, "ERR".to_string())
            }
        };

        frame.fill_text(Text {
            content: label,
            position: center,
            color: accent,
            size: 11.0.into(),
            align_x: alignment::Horizontal::Center.into(),
            align_y: alignment::Vertical::Center.into(),
            ..Text::default()
        });

        vec![frame.into_geometry()]
    }
}

/// Real-time speed waveform sparkline inside each download card.
#[derive(Debug, Clone)]
pub struct SpeedWaveCanvas {
    pub samples: VecDeque<f32>,
    pub active: bool,
    pub completed: bool,
    pub time: f32,
}

impl<Message> canvas::Program<Message> for SpeedWaveCanvas {
    type State = ();

    fn draw(
        &self,
        _state: &Self::State,
        renderer: &Renderer,
        _theme: &Theme,
        bounds: Rectangle,
        cursor: mouse::Cursor,
    ) -> Vec<canvas::Geometry> {
        let mut frame = Frame::new(renderer, bounds.size());
        let w = bounds.width;
        let h = bounds.height;

        let baseline = Path::line(Point::new(0.0, h - 2.0), Point::new(w, h - 2.0));
        frame.stroke(
            &baseline,
            Stroke::default()
                .with_color(Color::from_rgba(1.0, 1.0, 1.0, 0.08))
                .with_width(1.0),
        );

        let n = self.samples.len();
        if n < 2 {
            return vec![frame.into_geometry()];
        }

        let max_val = self.samples.iter().copied().fold(0.5_f32, f32::max);

        let points: Vec<Point> = self
            .samples
            .iter()
            .enumerate()
            .map(|(i, &val)| {
                let x = (i as f32 / (n - 1) as f32) * w;
                let norm = (val / max_val).clamp(0.0, 1.0);
                let shimmer = if self.active && val > 0.01 {
                    (self.time * 5.0 + i as f32 * 0.4).sin() * 0.9
                } else {
                    0.0
                };
                let y = (h - 4.0) - norm * (h - 10.0) + shimmer;
                Point::new(x, y.clamp(3.0, h - 3.0))
            })
            .collect();

        let area = Path::new(|b| {
            b.move_to(Point::new(0.0, h - 2.0));
            for p in &points {
                b.line_to(*p);
            }
            b.line_to(Point::new(w, h - 2.0));
            b.close();
        });

        let (fill_color, stroke_color) = if self.completed {
            (
                Color::from_rgba(0.26, 0.92, 0.68, 0.14),
                Color::from_rgba(0.26, 0.92, 0.68, 0.80),
            )
        } else if self.active {
            (
                Color::from_rgba(0.32, 0.84, 1.0, 0.18),
                Color::from_rgba(0.45, 0.90, 1.0, 0.95),
            )
        } else {
            (
                Color::from_rgba(0.70, 0.76, 0.88, 0.08),
                Color::from_rgba(0.70, 0.76, 0.88, 0.42),
            )
        };

        frame.fill(&area, fill_color);

        let curve = Path::new(|b| {
            b.move_to(points[0]);
            for pair in points.windows(2) {
                let mid = Point::new(
                    (pair[0].x + pair[1].x) * 0.5,
                    (pair[0].y + pair[1].y) * 0.5,
                );
                b.quadratic_curve_to(pair[0], mid);
            }
            if let Some(last) = points.last() {
                b.line_to(*last);
            }
        });
        frame.stroke(
            &curve,
            Stroke::default()
                .with_color(stroke_color)
                .with_width(1.8)
                .with_line_cap(canvas::LineCap::Round),
        );

        if self.active
            && let Some(last) = points.last()
        {
            frame.fill(
                &Path::circle(*last, 4.6),
                Color::from_rgba(0.45, 0.90, 1.0, 0.28),
            );
            frame.fill(
                &Path::circle(*last, 2.6),
                Color::from_rgb(0.90, 0.98, 1.0),
            );
        }

        if let Some(cp) = cursor.position_in(bounds) {
            let idx = ((cp.x / w) * (n - 1) as f32).round() as usize;
            if let Some(pt) = points.get(idx) {
                let guide = Path::line(Point::new(pt.x, 2.0), Point::new(pt.x, h - 2.0));
                frame.stroke(
                    &guide,
                    Stroke::default()
                        .with_color(Color::from_rgba(1.0, 1.0, 1.0, 0.28))
                        .with_width(1.0),
                );
                frame.fill(&Path::circle(*pt, 3.0), Color::WHITE);
                if let Some(val) = self.samples.get(idx) {
                    frame.fill_text(Text {
                        content: format!("{val:.1} MB/s"),
                        position: Point::new((pt.x + 6.0).min(w - 58.0), 4.0),
                        color: Color::from_rgba(0.95, 0.98, 1.0, 0.95),
                        size: 10.0.into(),
                        ..Text::default()
                    });
                }
            }
        }

        vec![frame.into_geometry()]
    }
}

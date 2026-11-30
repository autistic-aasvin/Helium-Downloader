#![cfg_attr(
    all(not(debug_assertions), target_os = "windows"),
    windows_subsystem = "windows"
)]

mod animations;
mod model;
mod platform;
mod ui;
mod updater;
mod ytdlp;

use iced::{Size, window};
use ui::HeliumApp;

fn main() -> iced::Result {
    #[cfg(target_os = "macos")]
    let platform_specific = window::settings::PlatformSpecific {
        title_hidden: true,
        titlebar_transparent: true,
        fullsize_content_view: true,
    };

    #[cfg(not(target_os = "macos"))]
    let platform_specific = Default::default();

    iced::application(HeliumApp::boot, HeliumApp::update, HeliumApp::view)
        .title(HeliumApp::title)
        .theme(HeliumApp::theme)
        .style(HeliumApp::app_style)
        .subscription(HeliumApp::subscription)
        .window(window::Settings {
            size: Size::new(820.0, 560.0),
            min_size: Some(Size::new(660.0, 460.0)),
            position: window::Position::Centered,
            transparent: cfg!(target_os = "macos"),
            blur: cfg!(any(target_os = "macos", target_os = "windows")),
            platform_specific,
            ..Default::default()
        })
        .antialiasing(true)
        .run()
}

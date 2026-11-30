mod admin;
mod animations;
mod macos;
mod model;
mod ui;
mod updater;
mod ytdlp;

use iced::{Size, window};
use ui::HeliumApp;

fn main() -> iced::Result {
    iced::application(HeliumApp::boot, HeliumApp::update, HeliumApp::view)
        .title(HeliumApp::title)
        .theme(HeliumApp::theme)
        .style(HeliumApp::app_style)
        .subscription(HeliumApp::subscription)
        .window(window::Settings {
            size: Size::new(820.0, 560.0),
            min_size: Some(Size::new(660.0, 460.0)),
            position: window::Position::Centered,
            transparent: true,
            blur: true,
            platform_specific: window::settings::PlatformSpecific {
                title_hidden: true,
                titlebar_transparent: true,
                fullsize_content_view: true,
            },
            ..Default::default()
        })
        .antialiasing(true)
        .run()
}

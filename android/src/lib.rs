//! Pure-Rust Android NDK entry point (`NativeActivity`) for Helium Downloader.

pub mod render;

use std::num::NonZeroU32;
use std::rc::Rc;

use render::ShellState;
use softbuffer::{Context, Surface};
use winit::application::ApplicationHandler;
use winit::event::{ElementState, MouseButton, TouchPhase, WindowEvent};
use winit::event_loop::{ActiveEventLoop, EventLoop};
use winit::window::{Window, WindowId};

#[cfg(target_os = "android")]
use winit::platform::android::EventLoopBuilderExtAndroid;
#[cfg(target_os = "android")]
use winit::platform::android::activity::AndroidApp;

struct HeliumMobileShell {
    window: Option<Rc<Window>>,
    context: Option<Context<Rc<Window>>>,
    surface: Option<Surface<Rc<Window>, Rc<Window>>>,
    state: ShellState,
    cursor_pos: (f32, f32),
}

impl Default for HeliumMobileShell {
    fn default() -> Self {
        Self {
            window: None,
            context: None,
            surface: None,
            state: ShellState::default(),
            cursor_pos: (0.0, 0.0),
        }
    }
}

impl ApplicationHandler for HeliumMobileShell {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.window.is_some() {
            return;
        }
        let attrs = Window::default_attributes().with_title("Helium");
        if let Ok(window) = event_loop.create_window(attrs) {
            let window = Rc::new(window);
            let context = Context::new(window.clone()).ok();
            let surface = context
                .as_ref()
                .and_then(|ctx| Surface::new(ctx, window.clone()).ok());
            window.request_redraw();
            self.window = Some(window);
            self.context = context;
            self.surface = surface;
        }
    }

    fn suspended(&mut self, _event_loop: &ActiveEventLoop) {
        // Android destroys the underlying NativeWindow / SurfaceView when suspended.
        self.surface = None;
        self.context = None;
        self.window = None;
    }

    fn window_event(
        &mut self,
        event_loop: &ActiveEventLoop,
        _window_id: WindowId,
        event: WindowEvent,
    ) {
        match event {
            WindowEvent::CloseRequested => event_loop.exit(),
            WindowEvent::Resized(_) => {
                if let Some(window) = &self.window {
                    window.request_redraw();
                }
            }
            WindowEvent::CursorMoved { position, .. } => {
                self.cursor_pos = (position.x as f32, position.y as f32);
            }
            WindowEvent::MouseInput {
                state: ElementState::Released,
                button: MouseButton::Left,
                ..
            } => {
                if self.state.handle_tap(self.cursor_pos.0, self.cursor_pos.1) {
                    if let Some(window) = &self.window {
                        window.request_redraw();
                    }
                }
            }
            WindowEvent::Touch(touch) => {
                if touch.phase == TouchPhase::Ended
                    && self
                        .state
                        .handle_tap(touch.location.x as f32, touch.location.y as f32)
                {
                    if let Some(window) = &self.window {
                        window.request_redraw();
                    }
                }
            }
            WindowEvent::RedrawRequested => {
                let (Some(window), Some(surface)) = (&self.window, &mut self.surface) else {
                    return;
                };
                let size = window.inner_size();
                let (Some(w), Some(h)) = (NonZeroU32::new(size.width), NonZeroU32::new(size.height))
                else {
                    return;
                };
                if surface.resize(w, h).is_err() {
                    return;
                }
                if let Ok(mut buffer) = surface.buffer_mut() {
                    self.state.render(&mut buffer, w.get(), h.get());
                    let _ = buffer.present();
                }
            }
            _ => {}
        }
    }
}

/// Android NDK entry point loaded by Android's `NativeActivity`.
#[cfg(target_os = "android")]
#[unsafe(no_mangle)]
pub extern "C" fn android_main(app: AndroidApp) {
    let event_loop = EventLoop::builder()
        .with_android_app(app)
        .build()
        .expect("Failed to create Android event loop");
    let mut shell = HeliumMobileShell::default();
    let _ = event_loop.run_app(&mut shell);
}

/// Optional desktop preview runner for testing the Android NDK shell UI locally.
#[cfg(not(target_os = "android"))]
pub fn run_desktop_preview() {
    let event_loop = EventLoop::new().expect("Failed to create preview event loop");
    let mut shell = HeliumMobileShell::default();
    let _ = event_loop.run_app(&mut shell);
}

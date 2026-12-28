//! The icon next to the clock (Windows' notification area), for running on while the window is
//! closed. A click opens the window again; a right-click offers Open and Quit.
//!
//! Windows only for now ([`AVAILABLE`]); elsewhere there is no icon and the X button just quits.
//! The icon itself is drawn by the `tray-icon` package, which also puts it back when Windows'
//! taskbar restarts. If it ever goes missing, starting BitDinghy.exe again opens the window (see
//! `Command::Show` in dinghy-core's `remote.rs`).

use dinghy_core::display::format_speed;
use dinghy_core::{DownloadSnapshot, DownloadStatus};

pub use platform::Tray;

/// Whether this system has a place for the icon.
pub const AVAILABLE: bool = cfg!(windows);

/// What the person clicked on the icon or its menu.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Click {
    Open,
    Quit,
}

/// The text shown when the mouse rests on the icon. `finished`: downloads that finished since the
/// window was last looked at. (Windows shows at most 127 characters.)
pub fn hover_text(downloads: &[DownloadSnapshot], finished: usize) -> String {
    let going: Vec<&DownloadSnapshot> = downloads
        .iter()
        .filter(|download| {
            matches!(
                download.status,
                DownloadStatus::Downloading
                    | DownloadStatus::GettingInfo
                    | DownloadStatus::Checking
            )
        })
        .collect();
    let mut text = dinghy_core::APP_NAME.to_string();
    if going.is_empty() {
        text.push_str("\nNothing downloading");
    } else {
        let speed = going
            .iter()
            .map(|download| download.download_bytes_per_second)
            .sum();
        text.push_str(&format!(
            "\n{} downloading, {}",
            going.len(),
            format_speed(speed)
        ));
    }
    if finished > 0 {
        text.push_str(&format!("\n{finished} finished"));
    }
    text
}

/// A picture as raw red-green-blue-alpha bytes: (bytes, width, height).
type Picture = (Vec<u8>, u32, u32);

/// The same picture with an orange dot in the bottom right corner: a download finished.
fn with_dot((mut pixels, width, height): Picture) -> Picture {
    const DOT: [u8; 4] = [0xFF, 0x9B, 0x52, 0xFF];
    const RING: [u8; 4] = [0x07, 0x1A, 0x2B, 0xFF];
    let size = width.min(height) as f32;
    let (radius, ring) = (size * 0.19, size * 0.25);
    let (center_x, center_y) = (width as f32 - ring, height as f32 - ring);
    for (at, pixel) in pixels.as_chunks_mut::<4>().0.iter_mut().enumerate() {
        let x = (at as u32 % width) as f32 + 0.5;
        let y = (at as u32 / width) as f32 + 0.5;
        let distance = (x - center_x).hypot(y - center_y);
        if distance <= radius {
            *pixel = DOT;
        } else if distance <= ring {
            *pixel = RING;
        }
    }
    (pixels, width, height)
}

/// The icon's picture (32 x 32; Windows makes it smaller where needed).
fn picture() -> Option<Picture> {
    crate::brand::decode_png_bytes(include_bytes!("../../../assets/icons/favicon-32x32.png"))
}

#[cfg(windows)]
mod platform {
    use std::sync::{Arc, Mutex, PoisonError};

    use eframe::egui;
    use tray_icon::menu::{Menu, MenuEvent, MenuItem};
    use tray_icon::{
        Icon, MouseButton, MouseButtonState, TrayIcon, TrayIconBuilder, TrayIconEvent,
    };

    use super::{Click, Picture, picture, with_dot};

    /// The names of the menu's two lines, to recognise them by.
    const OPEN: &str = "open";
    const QUIT: &str = "quit";

    /// Clicks waiting for the window to act on them. One queue for the whole program, not one per
    /// icon: `tray-icon` takes a click handler only once, and the icon can come and go with the
    /// setting.
    static CLICKS: Mutex<Vec<Click>> = Mutex::new(Vec::new());

    fn clicked(click: Click, ctx: &egui::Context) {
        CLICKS
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .push(click);
        // Wakes the window up, so `logic` in main.rs looks at the queue.
        ctx.request_repaint();
    }

    /// The icon. It disappears when this is dropped.
    pub struct Tray {
        icon: TrayIcon,
        plain: Icon,
        dotted: Icon,
        /// What it shows now: the hover text, and whether it has the dot.
        shown: (String, bool),
    }

    impl Tray {
        /// Shows the icon. Must be called on the window's own thread. `None` if it can't be made.
        pub fn new(ctx: &egui::Context) -> Option<Tray> {
            let to_icon = |(pixels, width, height): Picture| Icon::from_rgba(pixels, width, height);
            let plain = to_icon(picture()?).ok()?;
            let dotted = to_icon(with_dot(picture()?)).ok()?;

            let menu = Menu::new();
            menu.append(&MenuItem::with_id(OPEN, "Open BitDinghy", true, None))
                .ok()?;
            menu.append(&MenuItem::with_id(QUIT, "Quit BitDinghy", true, None))
                .ok()?;

            // Setting them again, for a second icon, changes nothing: it is the same queue.
            let menu_ctx = ctx.clone();
            MenuEvent::set_event_handler(Some(Arc::new(move |event: MenuEvent| {
                if event.id == OPEN {
                    clicked(Click::Open, &menu_ctx);
                } else if event.id == QUIT {
                    clicked(Click::Quit, &menu_ctx);
                }
            })));
            let icon_ctx = ctx.clone();
            TrayIconEvent::set_event_handler(Some(move |event: TrayIconEvent| {
                if let TrayIconEvent::Click {
                    button: MouseButton::Left,
                    button_state: MouseButtonState::Up,
                    ..
                } = event
                {
                    clicked(Click::Open, &icon_ctx);
                }
            }));

            let icon = TrayIconBuilder::new()
                .with_menu(Box::new(menu))
                .with_menu_on_left_click(false)
                .with_icon(plain.clone())
                .with_tooltip(dinghy_core::APP_NAME)
                .build()
                .ok()?;
            Some(Tray {
                icon,
                plain,
                dotted,
                shown: (dinghy_core::APP_NAME.to_string(), false),
            })
        }

        /// The clicks since the last call.
        pub fn clicks(&self) -> Vec<Click> {
            std::mem::take(&mut *CLICKS.lock().unwrap_or_else(PoisonError::into_inner))
        }

        /// Changes the hover text and the dot, if they are different now.
        pub fn update(&mut self, text: String, dot: bool) {
            if self.shown.0 != text {
                let _ = self.icon.set_tooltip(Some(&text));
                self.shown.0 = text;
            }
            if self.shown.1 != dot {
                let icon = if dot { &self.dotted } else { &self.plain };
                let _ = self.icon.set_icon(Some(icon.clone()));
                self.shown.1 = dot;
            }
        }
    }
}

#[cfg(not(windows))]
mod platform {
    use eframe::egui;

    use super::Click;

    /// There is no icon on this system (see [`super::AVAILABLE`]).
    pub struct Tray;

    impl Tray {
        pub fn new(_ctx: &egui::Context) -> Option<Tray> {
            None
        }

        pub fn clicks(&self) -> Vec<Click> {
            Vec::new()
        }

        pub fn update(&mut self, _text: String, _dot: bool) {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests::snapshot;

    #[test]
    fn the_hover_text_says_what_is_going_on() {
        assert_eq!(hover_text(&[], 0), "BitDinghy\nNothing downloading");
        let mut one = snapshot(DownloadStatus::Downloading, 0, 0);
        one.download_bytes_per_second = 1024 * 1024;
        let two = snapshot(DownloadStatus::GettingInfo, 0, 0);
        let sharing = snapshot(DownloadStatus::Finished, 0, 0);
        assert_eq!(
            hover_text(&[one, two, sharing.clone()], 0),
            "BitDinghy\n2 downloading, 1.0 MiB/s"
        );
        assert_eq!(
            hover_text(&[sharing], 3),
            "BitDinghy\nNothing downloading\n3 finished"
        );
        let many = vec![snapshot(DownloadStatus::Downloading, 0, 0); 5000];
        assert!(hover_text(&many, 5000).chars().count() <= 127);
    }

    #[test]
    fn the_dot_changes_only_the_bottom_right_corner() {
        let plain = picture().expect("the icon decodes");
        assert_eq!((plain.1, plain.2), (32, 32));
        let dotted = with_dot(plain.clone());
        let at = |picture: &Picture, x: usize, y: usize| {
            let start = (y * 32 + x) * 4;
            picture.0[start..start + 4].to_vec()
        };
        assert_eq!(at(&dotted, 24, 24), [0xFF, 0x9B, 0x52, 0xFF]);
        for (x, y) in [(0, 0), (16, 8), (31, 0), (0, 31), (8, 16)] {
            assert_eq!(at(&dotted, x, y), at(&plain, x, y), "{x},{y}");
        }
    }
}

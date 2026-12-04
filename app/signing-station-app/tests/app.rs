// SPDX-License-Identifier: MIT OR Apache-2.0
//! The application driven as a person drives it, on the host: keys in,
//! screens out. `make test` runs it; nothing is booted.

#![allow(
    clippy::unwrap_used,
    clippy::panic,
    reason = "test code: a failed step fails the test"
)]

use nowayos_display::Rect;
use nowayos_input::{InputEvent, KeyCode};
use nowayos_render_eg::{Rgb888, Theme};
use signing_station_app::App;

fn app() -> App {
    let metrics = Theme::<Rgb888>::light().metrics();
    App::new(metrics, Rect::new(0, 0, 960, 540)).unwrap()
}

#[test]
fn it_starts_on_the_stations_screen() {
    assert_eq!(app().screen(), "station");
}

#[test]
fn no_key_presses_anything_or_leaves_the_screen() {
    let mut app = app();
    for key in [KeyCode::TAB, KeyCode::ENTER, KeyCode::letter('y').unwrap()] {
        assert_eq!(app.handle(InputEvent::KeyDown(key)).unwrap(), None);
        assert_eq!(app.handle(InputEvent::KeyUp(key)).unwrap(), None);
    }
    assert_eq!(app.screen(), "station");
}

#[test]
fn a_screen_no_file_names_is_refused() {
    let mut app = app();
    assert!(app.show("nowhere").is_err());
    assert_eq!(app.screen(), "station");
}

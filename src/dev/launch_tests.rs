//! The launch spec every window opens with: one title, one size, one screen per launch.
//!
//! No window opens here. `app_spec` is the exact spec `main` hands Rune, read back
//! before any event loop exists.

use crate::demo::{DemoScreen, Launch, WINDOW_SIZE, WINDOW_TITLE};
use crate::types::Screen;

#[test]
fn every_launch_opens_the_same_1280x720_window() {
    let spec = crate::app_spec();
    assert_eq!(spec.title, "Battle Draw");
    assert_eq!(spec.size, (1280.0, 720.0));
    assert_eq!(spec.title, WINDOW_TITLE);
    assert_eq!(spec.size, WINDOW_SIZE);
}

#[test]
fn each_demo_window_selects_its_screen() {
    for (launch, screen) in [
        (Launch::DemoWindow(DemoScreen::Battle), Screen::Battle),
        (Launch::DemoWindow(DemoScreen::Result), Screen::Result),
    ] {
        assert_eq!(
            launch.window_screen().map(DemoScreen::screen),
            Some(screen),
            "{launch:?} selects the wrong screen"
        );
    }
    // The headless launches never open a window, and a normal launch gets the app's own.
    assert_eq!(Launch::Normal.window_screen(), None);
    assert_eq!(Launch::Demo.window_screen(), None);
    assert_eq!(Launch::Play.window_screen(), None);
}

#[test]
fn each_demo_window_starts_on_the_screen_it_selects() {
    for (demo, screen) in [
        (DemoScreen::Battle, Screen::Battle),
        (DemoScreen::Result, Screen::Result),
    ] {
        assert_eq!(demo.screen(), screen);
        assert_eq!(
            crate::demo::window_state(demo).screen,
            screen,
            "{demo:?} starts its window on another screen"
        );
    }
}

#[test]
fn the_demo_window_flag_takes_its_exact_forms_only() {
    let parse = |args: &[&str]| Launch::parse(args.iter().map(|a| a.to_string()));
    // `--demo-window battle` is the flag plus an ignored word; the `=` form is a near
    // miss and stays a normal launch, which is the documented rule.
    assert_eq!(
        parse(&["--demo-window", "battle"]),
        Launch::DemoWindow(DemoScreen::Battle)
    );
    assert_eq!(parse(&["--demo-window=battle"]), Launch::Normal);
    assert_eq!(
        parse(&["--demo-window=result"]),
        Launch::DemoWindow(DemoScreen::Result)
    );
}

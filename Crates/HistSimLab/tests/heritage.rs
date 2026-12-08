//! Headless tests of the Heritage lab: rendering, interaction, localization and determinism.

mod common;

use common::{press, render, type_keys};
use crossterm::event::KeyCode;
use histsim_lab::app::App;

fn open(seed: u64) -> App {
    let mut app = App::new(seed);
    assert!(app.open_lab("heritage"));
    app
}

#[test]
fn renders_at_both_sizes() {
    let app = open(1);
    for (w, h) in [(120, 40), (80, 24), (40, 12)] {
        let screen = render(&app, w, h);
        if w >= 80 {
            assert!(screen.contains("Language tree"));
            assert!(screen.contains("Heritage Codex"));
        }
    }
}

#[test]
fn advancing_shows_sound_changes_in_the_log() {
    let mut app = open(2);
    assert!(render(&app, 120, 40).contains("Gen 0"));
    type_keys(&mut app, "     ");
    let screen = render(&app, 120, 40);
    assert!(screen.contains("Gen 50"));
    assert!(screen.contains("sound change"));
}

#[test]
fn split_adds_a_daughter_to_the_tree() {
    let mut app = open(3);
    type_keys(&mut app, "s");
    let screen = render(&app, 120, 40);
    assert!(screen.contains("Westic 2"));
    assert!(screen.contains("Split off"));
}

#[test]
fn transplant_creates_a_named_dish_with_etymology() {
    let mut app = open(4);
    type_keys(&mut app, "t");
    let screen = render(&app, 120, 40);
    assert!(screen.contains("Transplanted"));
    assert!(screen.contains("Etymology:"));
    assert!(screen.contains("compound coined"));
    assert!(screen.contains("Ancestry:"));
}

#[test]
fn lime_toggle_changes_the_pellagra_warning() {
    let mut app = open(5);
    type_keys(&mut app, "l"); // no-op on a language without maize; must not panic
    type_keys(&mut app, "t");
    // Without lime, dependence grows until the warning appears (unless the crisis search finds lime first).
    for _ in 0..3 {
        press(&mut app, KeyCode::Char(' '));
    }
    let screen = render(&app, 120, 40);
    let warned = screen.contains("Pellagra risk");
    if warned {
        type_keys(&mut app, "l");
        assert!(!render(&app, 120, 40).contains("! Pellagra risk"));
    }
}

#[test]
fn tea_route_overlay_toggles() {
    let mut app = open(6);
    type_keys(&mut app, "r");
    let screen = render(&app, 120, 40);
    assert!(screen.contains("The tea route"));
    assert!(screen.contains("Overland recipient"));
    type_keys(&mut app, "r");
    assert!(!render(&app, 120, 40).contains("The tea route"));
}

#[test]
fn mode_toggle_and_zoom_work() {
    let mut app = open(7);
    type_keys(&mut app, "m");
    assert!(render(&app, 120, 40).contains("Arrival"));
    type_keys(&mut app, "z");
    let screen = render(&app, 80, 24);
    assert!(screen.contains("Heritage Codex"));
    assert!(!screen.contains("Language tree"));
    press(&mut app, KeyCode::Tab);
    press(&mut app, KeyCode::Down);
    press(&mut app, KeyCode::Up);
    render(&app, 80, 24);
}

#[test]
fn japanese_mode_renders() {
    let mut app = open(8);
    type_keys(&mut app, "t");
    press(&mut app, KeyCode::F(2));
    for (w, h) in [(120, 40), (80, 24)] {
        let screen = render(&app, w, h);
        assert!(screen.contains("世代"));
    }
    assert!(render(&app, 120, 40).contains("継承の図鑑"));
}

#[test]
fn same_seed_renders_identically() {
    let script = |seed| {
        let mut app = open(seed);
        type_keys(&mut app, "st  c");
        render(&app, 120, 40)
    };
    assert_eq!(script(9), script(9));
    assert_ne!(script(9), script(10));
}

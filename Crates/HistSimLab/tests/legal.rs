//! Headless tests of the Law and Agency lab.

mod common;

use common::{press, render, type_keys};
use crossterm::event::KeyCode;
use histsim_lab::app::App;

fn open(seed: u64) -> App {
    let mut app = App::new(seed);
    assert!(app.open_lab("legal"));
    app
}

#[test]
fn opens_and_renders_at_both_sizes() {
    let app = open(1);
    for (w, h) in [(120, 40), (80, 24), (60, 16), (30, 8)] {
        let screen = render(&app, w, h);
        assert!(!screen.is_empty());
    }
    let wide = render(&app, 120, 40);
    for needle in [
        "Clause ladders",
        "Law-change procedure",
        "Agency stocks",
        "Legitimacy tension",
        "Event log",
        "Feudal monarchy",
        "Serfdom",
        "Why practice moves",
    ] {
        assert!(wide.contains(needle), "missing {needle}\n{wide}");
    }
    let compact = render(&app, 80, 24);
    assert!(compact.contains("Assent of the"), "{compact}");
}

#[test]
fn proposing_and_stepping_change_visible_state() {
    let mut app = open(2);
    let before = render(&app, 120, 40);
    press(&mut app, KeyCode::Enter);
    let proposed = render(&app, 120, 40);
    assert_ne!(before, proposed);
    assert!(proposed.contains("Bill introduced"));
    assert!(proposed.contains("Pending bill"));
    press(&mut app, KeyCode::Char(' '));
    press(&mut app, KeyCode::Char(' '));
    let stepped = render(&app, 120, 40);
    assert_ne!(proposed, stepped);
    press(&mut app, KeyCode::Char('e'));
    assert!(render(&app, 120, 40).contains("Enforcement push"));
}

#[test]
fn arrows_choose_domain_and_target() {
    let mut app = open(3);
    let before = render(&app, 80, 24);
    press(&mut app, KeyCode::Down);
    let moved = render(&app, 80, 24);
    assert_ne!(before, moved);
    press(&mut app, KeyCode::Right);
    assert_ne!(moved, render(&app, 80, 24));
}

#[test]
fn archetype_cycle_shows_other_procedures_and_customary_refuses() {
    let mut app = open(4);
    type_keys(&mut app, "a");
    let theocracy = render(&app, 120, 40);
    assert!(theocracy.contains("Council of the clergy"), "{theocracy}");
    type_keys(&mut app, "a");
    let parliament = render(&app, 120, 40);
    assert!(parliament.contains("Judicial review"), "{parliament}");
    type_keys(&mut app, "a");
    let party = render(&app, 120, 40);
    assert!(party.contains("Party congress"), "{party}");
    assert!(party.contains("as reported"));
    type_keys(&mut app, "a");
    let customary = render(&app, 120, 40);
    assert!(customary.contains("Customary band"), "{customary}");
    press(&mut app, KeyCode::Enter);
    let refused = render(&app, 120, 40);
    assert!(refused.contains("No writing"), "{refused}");
    for _ in 0..40 {
        press(&mut app, KeyCode::Char(' '));
    }
    assert!(render(&app, 120, 40).contains("Custom drifts"));
}

#[test]
fn a_bill_can_be_enacted_and_practice_lags() {
    let mut app = open(3);
    press(&mut app, KeyCode::Enter);
    let mut screen = String::new();
    for _ in 0..60 {
        press(&mut app, KeyCode::Char(' '));
        press(&mut app, KeyCode::Char('b'));
        screen = render(&app, 120, 40);
        if screen.contains("ENACTED") {
            break;
        }
    }
    assert!(screen.contains("ENACTED"), "{screen}");
    assert!(screen.contains("practice will lag"));
}

#[test]
fn japanese_mode_renders() {
    let mut app = open(5);
    press(&mut app, KeyCode::F(2));
    press(&mut app, KeyCode::Enter);
    press(&mut app, KeyCode::Char(' '));
    for (w, h) in [(120, 40), (80, 24)] {
        let screen = render(&app, w, h);
        assert!(screen.contains("条項の階段"), "{screen}");
        assert!(screen.contains("立法手続"));
    }
    assert!(render(&app, 120, 40).contains("法案提出"));
}

#[test]
fn same_seed_renders_identically() {
    let play = |seed: u64| {
        let mut app = open(seed);
        type_keys(&mut app, "  b e ");
        press(&mut app, KeyCode::Enter);
        type_keys(&mut app, "   bB  y");
        render(&app, 120, 40)
    };
    assert_eq!(play(9), play(9));
}

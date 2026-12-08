//! Headless tests of the Economy lab: rendering at two sizes, key interactions, Japanese mode, determinism.

mod common;

use common::{press, render, type_keys};
use crossterm::event::KeyCode;
use histsim_lab::app::App;

fn open(seed: u64) -> App {
    let mut app = App::new(seed);
    assert!(app.open_lab("allocation"));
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
    for text in [
        "Allocation mix",
        "Goods",
        "Groups",
        "Causes",
        "Event log",
        "Grain",
        "Welfare",
    ] {
        assert!(wide.contains(text), "missing {text}\n{wide}");
    }
    let compact = render(&app, 80, 24);
    assert!(compact.contains("Grain") && compact.contains("Valley farmers"));
}

#[test]
fn stepping_and_mix_keys_change_the_screen() {
    let mut app = open(2);
    let before = render(&app, 120, 40);
    type_keys(&mut app, "2+++");
    let after_mix = render(&app, 120, 40);
    assert_ne!(before, after_mix);
    type_keys(&mut app, " n");
    assert_ne!(after_mix, render(&app, 120, 40));
}

#[test]
fn pure_redistribution_shows_a_reporting_gap_and_queues() {
    let mut app = open(3);
    type_keys(&mut app, "2++++++++++");
    type_keys(&mut app, "nnnn");
    let screen = render(&app, 120, 40);
    assert!(screen.contains("Plan: reported"));
    assert!(screen.contains("Plan: true"));
    assert!(screen.contains("hide capacity"), "{screen}");
}

#[test]
fn dual_track_and_harvest_shock_are_logged() {
    let mut app = open(4);
    type_keys(&mut app, "3+nn");
    type_keys(&mut app, "d[[[[n");
    type_keys(&mut app, "hn");
    let screen = render(&app, 120, 40);
    assert!(screen.contains("price regime now dual"), "{screen}");
    assert!(screen.contains("Harvest failure"), "{screen}");
}

#[test]
fn selection_and_quota_keys_work() {
    let mut app = open(5);
    press(&mut app, KeyCode::Down);
    press(&mut app, KeyCode::Right);
    type_keys(&mut app, "pq");
    let screen = render(&app, 120, 40);
    assert!(screen.contains("▶Cloth"));
    assert!(screen.contains("▶Hill weavers"));
    assert!(screen.contains("Quota of Cloth set to 110%"));
    type_keys(&mut app, "aaar");
    assert!(!render(&app, 120, 40).contains("Quota of Cloth"));
}

#[test]
fn japanese_mode_renders() {
    let mut app = open(6);
    press(&mut app, KeyCode::F(2));
    type_keys(&mut app, "dh n");
    for (w, h) in [(120, 40), (80, 24)] {
        let screen = render(&app, w, h);
        assert!(screen.contains("穀物"), "{screen}");
        assert!(screen.contains("集団") || screen.contains("谷の農民"));
    }
    assert!(render(&app, 120, 40).contains("不作"));
}

#[test]
fn same_seed_gives_same_screen() {
    let play = |seed| {
        let mut app = open(seed);
        type_keys(&mut app, "2++nnd[3-nnhn");
        (render(&app, 120, 40), render(&app, 80, 24))
    };
    assert_eq!(play(9), play(9));
    assert_ne!(play(9).0, play(10).0);
}

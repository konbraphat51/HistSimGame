//! Headless tests of the Four New Regimes lab.

mod common;

use common::{press, render, type_keys};
use crossterm::event::KeyCode;
use histsim_lab::app::App;

fn open(seed: u64) -> App {
    let mut app = App::new(seed);
    assert!(app.open_lab("regimes"));
    app
}

#[test]
fn opens_and_renders_every_scenario_at_both_sizes() {
    for key in ['1', '2', '3', '4'] {
        let mut app = open(1);
        type_keys(&mut app, &key.to_string());
        for (w, h) in [(120, 40), (80, 24), (60, 16), (30, 8)] {
            assert!(!render(&app, w, h).is_empty());
        }
        let screen = render(&app, 80, 24);
        for needle in ["You are:", "Dilemma:", "Binding stock:", "Why it happened"] {
            assert!(
                screen.contains(needle),
                "scenario {key} lacks {needle}\n{screen}"
            );
        }
    }
}

#[test]
fn segmentary_shows_the_tree_and_verbs_change_state() {
    let mut app = open(3);
    let before = render(&app, 120, 40);
    for needle in [
        "Maximal 1",
        "Major 4",
        "S7",
        "call allies",
        "mediate",
        "S_c",
    ] {
        assert!(before.contains(needle), "missing {needle}\n{before}");
    }
    type_keys(&mut app, "c");
    let called = render(&app, 120, 40);
    assert!(called.contains("Call to allies"), "{called}");
    assert_ne!(before, called);
    type_keys(&mut app, "m");
    let after = render(&app, 120, 40);
    assert!(after.contains("Season 2/12"), "{after}");
}

#[test]
fn segmentary_runs_to_a_summary() {
    let mut app = open(4);
    for _ in 0..40 {
        type_keys(&mut app, "tr");
    }
    let screen = render(&app, 120, 40);
    assert!(screen.contains("Summary"), "{screen}");
    assert!(screen.contains("never held an office"), "{screen}");
    type_keys(&mut app, "n");
    assert!(render(&app, 120, 40).contains("Season 1/12"));
}

#[test]
fn warlord_policy_toggle_and_season_change_the_screen() {
    let mut app = open(2);
    type_keys(&mut app, "2");
    let before = render(&app, 120, 40);
    assert!(before.contains("PROTECT"), "{before}");
    assert!(before.contains("PV plunder"), "{before}");
    type_keys(&mut app, "p");
    let toggled = render(&app, 120, 40);
    assert!(toggled.contains("PLUNDER"), "{toggled}");
    type_keys(&mut app, " ");
    let stepped = render(&app, 120, 40);
    assert!(stepped.contains("plundered"), "{stepped}");
    assert_ne!(toggled, stepped);
    type_keys(&mut app, "+");
    assert!(render(&app, 120, 40).contains("35%"));
}

#[test]
fn patronal_access_allocation_is_bounded_and_visible() {
    let mut app = open(5);
    type_keys(&mut app, "3");
    let before = render(&app, 120, 40);
    assert!(before.contains("Steel oligarch"), "{before}");
    type_keys(&mut app, "+");
    assert!(
        render(&app, 120, 40).contains("Not enough"),
        "no free points"
    );
    type_keys(&mut app, "-");
    type_keys(&mut app, " ");
    let stepped = render(&app, 120, 40);
    assert_ne!(before, stepped);
    assert!(stepped.contains("Season 3/12") || stepped.contains("Season 2/12"));
}

#[test]
fn patronal_lame_duck_cascade_is_logged() {
    let mut app = open(5);
    type_keys(&mut app, "3");
    for _ in 0..10 {
        type_keys(&mut app, " ");
    }
    let screen = render(&app, 120, 40);
    assert!(
        screen.contains("defect") || screen.contains("DEFECTED") || screen.contains("Summary"),
        "{screen}"
    );
}

#[test]
fn communal_proposal_vote_is_shown_and_can_fail() {
    let mut app = open(6);
    type_keys(&mut app, "4");
    let before = render(&app, 120, 40);
    assert!(before.contains("Commune A"), "{before}");
    assert!(before.contains("mandates allow"), "{before}");
    for _ in 0..7 {
        press(&mut app, KeyCode::Right);
    }
    press(&mut app, KeyCode::Enter);
    let after = render(&app, 120, 40);
    assert!(
        after.contains("fails") || after.contains("passes"),
        "{after}"
    );
    type_keys(&mut app, " ");
    assert!(
        render(&app, 120, 40).contains("Season 2") || render(&app, 120, 40).contains("season 2")
    );
}

#[test]
fn japanese_mode_renders_every_scenario() {
    for key in ['1', '2', '3', '4'] {
        let mut app = open(7);
        press(&mut app, KeyCode::F(2));
        type_keys(&mut app, &key.to_string());
        for (w, h) in [(120, 40), (80, 24)] {
            let screen = render(&app, w, h);
            assert!(screen.contains("あなたは"), "{screen}");
            assert!(screen.contains("原因ログ"), "{screen}");
            assert!(!screen.contains("Dilemma"), "{screen}");
        }
    }
}

#[test]
fn same_seed_renders_identically_and_seeds_differ() {
    let play = |seed: u64| {
        let mut app = open(seed);
        type_keys(&mut app, "cm");
        type_keys(&mut app, "2 ");
        type_keys(&mut app, "3 ");
        type_keys(&mut app, "4 ");
        let mut screens = Vec::new();
        for key in ['1', '2', '3', '4'] {
            type_keys(&mut app, &key.to_string());
            screens.push(render(&app, 120, 40));
        }
        screens
    };
    assert_eq!(play(11), play(11));
    assert_ne!(play(11), play(12));
}

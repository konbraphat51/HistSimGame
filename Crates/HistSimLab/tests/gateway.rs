//! Headless tests of the Firm as Gateway lab.

mod common;

use common::{press, render, type_keys};
use crossterm::event::KeyCode;
use histsim_lab::app::App;

fn open(seed: u64) -> App {
    let mut app = App::new(seed);
    assert!(app.open_lab("gateway"));
    app
}

#[test]
fn opens_and_renders_at_all_sizes() {
    let app = open(1);
    for (w, h) in [(120, 40), (80, 24), (60, 16), (30, 8), (20, 6)] {
        assert!(!render(&app, w, h).is_empty());
    }
    let wide = render(&app, 120, 40);
    for needle in [
        "House ledger",
        "Planned economy (A)",
        "Market economy (M)",
        "Machine tools",
        "Season log",
        "Why allocation moves",
        "Gains capture",
        "Dependency",
    ] {
        assert!(wide.contains(needle), "missing {needle}\n{wide}");
    }
    let compact = render(&app, 80, 24);
    assert!(compact.contains("Its gain (est.)"), "{compact}");
    assert!(compact.contains("House (exact)"), "{compact}");
}

#[test]
fn proposing_changes_state_and_logs_the_deal() {
    let mut app = open(2);
    let before = render(&app, 120, 40);
    press(&mut app, KeyCode::Enter);
    let after = render(&app, 120, 40);
    assert_ne!(before, after);
    assert!(after.contains("Deal done"), "{after}");
}

#[test]
fn quantity_keys_change_the_basket() {
    let mut app = open(3);
    let before = render(&app, 120, 40);
    press(&mut app, KeyCode::Right);
    let more = render(&app, 120, 40);
    assert_ne!(before, more);
    assert!(more.contains("45/80"), "{more}");
    type_keys(&mut app, "--");
    assert!(render(&app, 120, 40).contains("35/80"));
    press(&mut app, KeyCode::Down);
    press(&mut app, KeyCode::Char('+'));
    assert!(render(&app, 120, 40).contains("13/30"));
}

#[test]
fn true_view_reveals_hidden_values() {
    let mut app = open(4);
    let plain = render(&app, 120, 40);
    assert!(!plain.contains('▸'));
    type_keys(&mut app, "v");
    let truth = render(&app, 120, 40);
    assert!(truth.contains("TRUE"), "{truth}");
    assert!(truth.contains("true gain"), "{truth}");
    assert!(truth.contains("accepts") || truth.contains("refuses"));
}

#[test]
fn scenarios_speak_different_vocabularies() {
    let mut app = open(5);
    type_keys(&mut app, "2");
    let band = render(&app, 120, 40);
    assert!(band.contains("Foraging band"), "{band}");
    assert!(band.contains("He asks:"));
    assert!(band.contains("Unit of account:"));
    assert!(band.contains("Hunters share"));
    type_keys(&mut app, "v");
    assert!(render(&app, 120, 40).contains("fur animals"));
    type_keys(&mut app, "3");
    let steppe = render(&app, 120, 40);
    assert!(steppe.contains("Nomadic confederation"), "{steppe}");
    assert!(steppe.contains("Clans' loyalty"));
    assert!(steppe.contains("Memorials"));
}

#[test]
fn closing_the_market_blocks_trade_and_shows_raid_chance() {
    let mut app = open(6);
    type_keys(&mut app, "3");
    let open_screen = render(&app, 120, 40);
    type_keys(&mut app, "x");
    let closed = render(&app, 120, 40);
    assert!(closed.contains("Border market: CLOSED"), "{closed}");
    assert_ne!(open_screen, closed);
    press(&mut app, KeyCode::Enter);
    assert!(render(&app, 120, 40).contains("no trade this season"));
}

#[test]
fn policy_key_cycles_the_diversion() {
    let mut app = open(7);
    type_keys(&mut app, "p");
    let screen = render(&app, 120, 40);
    assert!(screen.contains("black market: 15%"), "{screen}");
    assert!(screen.contains("inspection"));
}

#[test]
fn compact_layout_pages_with_tab() {
    let mut app = open(8);
    let first = render(&app, 80, 24);
    press(&mut app, KeyCode::Tab);
    let second = render(&app, 80, 24);
    assert_ne!(first, second);
    assert!(second.contains("Allocation:"), "{second}");
    press(&mut app, KeyCode::Tab);
    let third = render(&app, 80, 24);
    assert!(third.contains("Gains capture"), "{third}");
    assert!(third.contains("Plan ministry"), "{third}");
}

#[test]
fn japanese_mode_renders() {
    let mut app = open(9);
    press(&mut app, KeyCode::F(2));
    press(&mut app, KeyCode::Enter);
    for (w, h) in [(120, 40), (80, 24)] {
        let screen = render(&app, w, h);
        assert!(screen.contains("家の帳簿"), "{screen}");
        assert!(screen.contains("計画経済"), "{screen}");
    }
    type_keys(&mut app, "2");
    assert!(render(&app, 120, 40).contains("狩猟採集バンド"));
    type_keys(&mut app, "3");
    assert!(render(&app, 80, 24).contains("遊牧連合"));
}

#[test]
fn same_seed_renders_identically() {
    let play = |seed: u64| {
        let mut app = open(seed);
        type_keys(&mut app, "2");
        press(&mut app, KeyCode::Enter);
        type_keys(&mut app, "++ ");
        press(&mut app, KeyCode::Enter);
        type_keys(&mut app, "v");
        render(&app, 120, 40)
    };
    assert_eq!(play(11), play(11));
}

//! Headless tests of the System Encounter lab.

mod common;

use common::{press, render, type_keys};
use crossterm::event::KeyCode;
use histsim_lab::app::App;

fn open(seed: u64) -> App {
    let mut app = App::new(seed);
    assert!(app.open_lab("encounter"));
    app
}

fn select_protocol(app: &mut App, steps: usize) {
    for _ in 0..steps {
        press(app, KeyCode::Right);
    }
}

#[test]
fn opens_and_renders_at_both_sizes() {
    let app = open(1);
    for (w, h) in [(120, 40), (80, 24), (60, 16), (30, 8)] {
        assert!(!render(&app, w, h).is_empty());
    }
    let wide = render(&app, 120, 40);
    for needle in [
        "Band egalitarianism",
        "Liberal market capitalism",
        "need and obligation",
        "class matrix",
        "Trading post with a made unit of account",
        "Debt dependence",
        "Protocols",
        "Selected protocol",
        "Why this year",
        "Events and causes",
        "Gift exchange",
        "treasury",
    ] {
        assert!(wide.contains(needle), "missing {needle}\n{wide}");
    }
    let compact = render(&app, 80, 24);
    for needle in [
        "Band egalitarianism",
        "N × M",
        "Protocols",
        "Selected",
        "Gift exchange",
    ] {
        assert!(compact.contains(needle), "missing {needle}\n{compact}");
    }
}

#[test]
fn keys_change_the_chosen_systems_and_bands() {
    let mut app = open(2);
    let before = render(&app, 120, 40);
    press(&mut app, KeyCode::Down);
    let next = render(&app, 120, 40);
    assert!(next.contains("Segmentary society"), "{next}");
    assert_ne!(before, next);
    // Tab moves to side B; Up cycles backwards from Liberal to the colonial company-state.
    press(&mut app, KeyCode::Tab);
    press(&mut app, KeyCode::Up);
    let b_changed = render(&app, 120, 40);
    assert!(b_changed.contains("Colonial company-state"), "{b_changed}");
    // The band of the focused side moves inside its range.
    let band_before = render(&app, 120, 40);
    press(&mut app, KeyCode::Char(']'));
    assert_ne!(band_before, render(&app, 120, 40));
}

#[test]
fn class_matrix_cell_follows_the_pair() {
    let mut app = open(3);
    assert!(render(&app, 120, 40).contains("N × M"));
    // Band (N) -> Chiefdom (P): the cell becomes P x M.
    press(&mut app, KeyCode::Down);
    press(&mut app, KeyCode::Down);
    let screen = render(&app, 120, 40);
    assert!(screen.contains("P × M"), "{screen}");
    assert!(
        screen.contains("Elite consumption drains bullion"),
        "{screen}"
    );
}

#[test]
fn unavailable_protocols_show_their_reasons() {
    let mut app = open(4);
    // Market trade: the band cannot speak it.
    select_protocol(&mut app, 5);
    let market = render(&app, 120, 40);
    assert!(market.contains("cannot speak it at all"), "{market}");
    press(&mut app, KeyCode::Enter);
    assert!(render(&app, 120, 40).contains("Cannot open:"));
    // Interstellar delayed trade needs band C8.
    select_protocol(&mut app, 8);
    let stellar = render(&app, 120, 40);
    assert!(stellar.contains("needs band C8"), "{stellar}");
    // Trust gate: private-order network needs more trust than first contact gives.
    select_protocol(&mut app, 2);
    let private = render(&app, 120, 40);
    assert!(private.contains("trust too low"), "{private}");
}

#[test]
fn the_default_protocol_is_makeshift_until_the_gateway_is_built() {
    let mut app = open(5);
    select_protocol(&mut app, 4);
    let before = render(&app, 120, 40);
    assert!(before.contains("makeshift"), "{before}");
    type_keys(&mut app, "g");
    let after = render(&app, 120, 40);
    assert!(after.contains("Gateway built"), "{after}");
    assert!(after.contains("built company trading post"), "{after}");
    assert!(after.contains("open"), "{after}");
    // Nothing is left to build for this protocol except the pair's upgrade, which is the second press.
    type_keys(&mut app, "g");
    assert_ne!(after, render(&app, 120, 40));
}

#[test]
fn a_channel_runs_and_explains_itself() {
    let mut app = open(6);
    press(&mut app, KeyCode::Enter);
    assert!(render(&app, 120, 40).contains("Channel opened: Gift exchange"));
    press(&mut app, KeyCode::Char(' '));
    let screen = render(&app, 120, 40);
    assert!(screen.contains("year 10"), "{screen}");
    assert!(screen.contains("trust Δ"), "{screen}");
    assert!(screen.contains("contamination A"), "{screen}");
    press(&mut app, KeyCode::Char('r'));
    let later = render(&app, 120, 40);
    assert!(later.contains("year 60"), "{later}");
    assert_ne!(screen, later);
    press(&mut app, KeyCode::Char('x'));
    assert!(render(&app, 120, 40).contains("Channel closed"));
}

#[test]
fn long_runs_keep_explaining_the_hazard() {
    let mut app = open(7);
    // Tributary empire (side A) meets liberal capitalism: choose by cycling A forward to it.
    for _ in 0..5 {
        press(&mut app, KeyCode::Down);
    }
    press(&mut app, KeyCode::Enter);
    for _ in 0..4 {
        type_keys(&mut app, "r");
    }
    let screen = render(&app, 120, 40);
    assert!(screen.contains("Tributary empire"), "{screen}");
    assert!(screen.contains("year 200"), "{screen}");
    assert!(
        screen.contains("Hazard") || screen.contains("hazard"),
        "{screen}"
    );
}

#[test]
fn japanese_mode_renders() {
    let mut app = open(8);
    press(&mut app, KeyCode::F(2));
    press(&mut app, KeyCode::Enter);
    press(&mut app, KeyCode::Char(' '));
    for (w, h) in [(120, 40), (80, 24)] {
        let screen = render(&app, w, h);
        assert!(screen.contains("バンド平等主義"), "{screen}");
        assert!(screen.contains("自由市場資本主義"), "{screen}");
        assert!(screen.contains("プロトコル"), "{screen}");
    }
    let wide = render(&app, 120, 40);
    assert!(wide.contains("クラスマトリクス"), "{wide}");
    assert!(wide.contains("出来事と原因"), "{wide}");
    assert!(wide.contains("チャネル開設"), "{wide}");
}

#[test]
fn same_seed_renders_identically() {
    let play = |seed: u64| {
        let mut app = open(seed);
        type_keys(&mut app, "g");
        select_protocol(&mut app, 4);
        type_keys(&mut app, "g");
        press(&mut app, KeyCode::Enter);
        type_keys(&mut app, " r");
        render(&app, 120, 40)
    };
    assert_eq!(play(9), play(9));
}

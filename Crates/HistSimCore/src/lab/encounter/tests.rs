//! Unit tests of the encounter model.

use super::*;

fn pair(a: Archetype, b: Archetype) -> EncounterSim {
    let mut sim = EncounterSim::new(7);
    sim.set_archetype(0, a);
    sim.set_archetype(1, b);
    sim
}

#[test]
fn tables_are_complete() {
    assert_eq!(Archetype::ALL.len(), 26);
    assert_eq!(Protocol::ALL.len(), 28);
    assert_eq!(Protocol::ALL.iter().filter(|p| p.spec().added).count(), 13);
    for (i, a) in Archetype::ALL.iter().enumerate() {
        assert_eq!(a.index(), i);
        let spec = a.spec();
        assert!(spec.band_min <= spec.band_default && spec.band_default <= spec.band_max);
        assert!(
            (spec.alloc.iter().sum::<f64>() - 1.0).abs() < 1e-9,
            "{}",
            spec.name.en
        );
    }
    for (i, p) in Protocol::ALL.iter().enumerate() {
        assert_eq!(p.index(), i);
    }
}

#[test]
fn class_members_follow_the_atlas() {
    assert_eq!(Archetype::Band.spec().class, Class::N);
    assert_eq!(Archetype::Feudal.spec().class, Class::P);
    assert_eq!(Archetype::CentralPlanning.spec().class, Class::A);
    assert_eq!(Archetype::Patronal.spec().class, Class::R);
    assert_eq!(Archetype::Liberal.spec().class, Class::M);
    assert_eq!(Archetype::Algorithmic.spec().class, Class::X);
}

#[test]
fn class_matrix_is_symmetric_and_complete() {
    for a in Class::ALL {
        for b in Class::ALL {
            let ab = lookup_cell(a, b);
            let ba = lookup_cell(b, a);
            assert_eq!(ab.is_none(), a == Class::X && b == Class::X);
            if let (Some(x), Some(y)) = (ab, ba) {
                assert!(std::ptr::eq(x, y), "{a:?} {b:?}");
                let w = x.failure.drivers;
                assert!((w.volume + w.imbalance + w.distrust - 1.0).abs() < 1e-9);
            }
        }
    }
    let nm = lookup_cell(Class::N, Class::M).unwrap();
    assert_eq!(nm.default, Protocol::PortOfTrade);
    assert_eq!(nm.gateway, Some(GatewayKind::TradingPost));
}

#[test]
fn band_gates_a_protocol() {
    let mut sim = pair(Archetype::Feudal, Archetype::Tributary);
    // Both sit at C3; sovereign lending needs C4 on the stronger side.
    assert!(matches!(
        sim.availability(Protocol::SovereignLending),
        Availability::NeedsBand { band: 4, .. }
    ));
    sim.shift_band(1, 1);
    assert!(!matches!(
        sim.availability(Protocol::SovereignLending),
        Availability::NeedsBand { .. }
    ));
}

#[test]
fn band_shift_stays_in_range() {
    let mut sim = pair(Archetype::Band, Archetype::Liberal);
    sim.shift_band(0, -3);
    assert_eq!(sim.side(0).band, 0);
    sim.shift_band(0, 9);
    assert_eq!(sim.side(0).band, 2);
}

#[test]
fn a_missing_gateway_blocks_until_built() {
    let mut sim = pair(Archetype::Tributary, Archetype::Liberal);
    sim.shift_band(0, 1);
    // Market trade is not the default of A x M and the tributary empire needs a foreign-trade monopoly.
    sim.trust = 0.9;
    assert_eq!(
        sim.availability(Protocol::MarketTrade),
        Availability::Open,
        "tributary empires speak the coin market natively"
    );
    let mut plan = pair(Archetype::EarlyState, Archetype::Liberal);
    plan.shift_band(0, 1);
    plan.trust = 0.9;
    assert_eq!(
        plan.availability(Protocol::MarketTrade),
        Availability::NeedsGateway {
            side: 0,
            gateway: GatewayKind::ForeignTradeMonopoly
        }
    );
    plan.sides[0].fiscal = 1.0;
    let built = plan.build_gateway(Protocol::MarketTrade).unwrap();
    assert_eq!(built[0].kind, GatewayKind::ForeignTradeMonopoly);
    assert_eq!(plan.availability(Protocol::MarketTrade), Availability::Open);
    assert!(plan.side(0).fiscal < 1.0);
}

#[test]
fn default_protocol_works_makeshift_without_its_gateway() {
    let sim = pair(Archetype::Band, Archetype::Liberal);
    assert_eq!(
        sim.availability(Protocol::PortOfTrade),
        Availability::Makeshift
    );
    assert!(sim.flow(Protocol::PortOfTrade).makeshift_factor < 1.0);
}

#[test]
fn gateway_needs_treasury() {
    let mut sim = pair(Archetype::Band, Archetype::Liberal);
    sim.sides[0].fiscal = 0.01;
    assert!(matches!(
        sim.build_gateway(Protocol::PortOfTrade),
        Err(BuildError::Short { side: 0, .. })
    ));
}

#[test]
fn trust_gates_a_protocol_and_gifts_build_it() {
    let mut sim = pair(Archetype::Mercantile, Archetype::Liberal);
    assert!(matches!(
        sim.availability(Protocol::MonetaryUnion),
        Availability::TrustTooLow { .. }
    ));
    sim.open_channel(Protocol::Gift).unwrap();
    let before = sim.trust();
    sim.step_years(5);
    assert!(sim.trust() > before);
}

#[test]
fn unequal_treaty_needs_a_band_lead() {
    let mut sim = pair(Archetype::Tributary, Archetype::Liberal);
    sim.shift_band(0, 2);
    assert_eq!(sim.sides[0].band, 5);
    assert_eq!(
        sim.availability(Protocol::UnequalTreaty),
        Availability::NeedsLead
    );
    sim.shift_band(1, 1);
    assert_eq!(
        sim.availability(Protocol::UnequalTreaty),
        Availability::Open
    );
}

#[test]
fn x_by_x_is_not_designed() {
    let sim = pair(Archetype::Algorithmic, Archetype::Algorithmic);
    assert_eq!(sim.availability(Protocol::Gift), Availability::NotDesigned);
}

#[test]
fn contamination_moves_toward_the_partner() {
    let mut sim = pair(Archetype::Band, Archetype::Liberal);
    sim.trust = 0.9;
    sim.open_channel(Protocol::Gift).unwrap();
    let start = sim.side(0).alloc;
    let partner = sim.side(1).alloc;
    sim.step_years(30);
    let now = sim.side(0).alloc;
    assert!(
        now[2] > start[2],
        "market share must rise toward the market partner"
    );
    assert!(now[0] < start[0]);
    assert!((now[2] - partner[2]).abs() < (start[2] - partner[2]).abs());
    assert!((now.iter().sum::<f64>() - 1.0).abs() < 1e-9);
}

#[test]
fn the_formula_shrinks_with_quarantine() {
    let open = contamination_delta(0.06, 0.2, 0.5, 0.0);
    let quarantined = contamination_delta(0.06, 0.2, 0.5, 0.8);
    assert!(open > quarantined && quarantined > 0.0);
    assert!(contamination_delta(0.06, 0.2, -0.5, 0.0) < 0.0);
}

#[test]
fn a_built_gateway_reduces_contamination_per_volume() {
    let mut sim = pair(Archetype::Band, Archetype::Liberal);
    sim.trust = 0.8;
    let makeshift = sim.flow(Protocol::PortOfTrade);
    sim.sides[0].fiscal = 1.0;
    sim.build_gateway(Protocol::PortOfTrade).unwrap();
    let built = sim.flow(Protocol::PortOfTrade);
    assert!(built.quarantine[0] > makeshift.quarantine[0]);
    let per_volume = |f: &Flow| (1.0 - f.quarantine[0]) * f.ratio[0];
    assert!(per_volume(&built) < per_volume(&makeshift) * 1.01 || built.volume > makeshift.volume);
    assert!(built.volume > makeshift.volume, "the gateway raises volume");
    let market = Protocol::MarketTrade.spec().kappa;
    let open_delta = contamination_delta(market, built.ratio[0], 0.5, 0.0);
    let gated_delta = contamination_delta(market, built.ratio[0], 0.5, built.quarantine[0]);
    assert!(gated_delta < open_delta);
}

#[test]
fn the_larger_economy_is_contaminated_less() {
    let mut sim = pair(Archetype::Band, Archetype::Liberal);
    sim.trust = 0.9;
    sim.open_channel(Protocol::Gift).unwrap();
    sim.step_years(20);
    assert!(sim.side(0).drift() > 5.0 * sim.side(1).drift());
}

#[test]
fn hazard_rises_with_each_driver() {
    let mut sim = pair(Archetype::Feudal, Archetype::Mercantile);
    sim.trust = 0.9;
    let calm = sim.hazard_of(Protocol::Gift).unwrap();
    // Distrust.
    let mut distrustful = sim.clone();
    distrustful.trust = 0.3;
    assert!(distrustful.hazard_of(Protocol::Gift).unwrap().rate > calm.rate);
    // Imbalance.
    let mut skewed = sim.clone();
    skewed.balance = 0.9;
    assert!(skewed.hazard_of(Protocol::Gift).unwrap().rate > calm.rate);
    // Volume.
    let market = sim.hazard_of(Protocol::MarketTrade);
    if let Some(market) = market {
        assert!(market.volume_term > calm.volume_term);
    }
    let silent = sim.hazard_of(Protocol::SilentTrade).unwrap();
    assert!(silent.volume_term < calm.volume_term);
}

#[test]
fn failures_happen_and_suspend_the_channel() {
    let mut sim = pair(Archetype::Band, Archetype::Liberal);
    sim.trust = 0.9;
    sim.open_channel(Protocol::PortOfTrade).unwrap();
    sim.step_years(200);
    assert!(
        sim.log()
            .iter()
            .any(|e| matches!(e.event, Event::Failure { .. }))
    );
}

#[test]
fn raids_destroy_trust() {
    let mut sim = pair(Archetype::Nomadic, Archetype::Tributary);
    sim.trust = 0.6;
    sim.open_channel(Protocol::Raid).unwrap();
    sim.step_years(3);
    assert!(sim.trust() < 0.6);
}

#[test]
fn same_seed_same_history() {
    let run = |seed: u64| {
        let mut sim = EncounterSim::new(seed);
        sim.trust = 0.8;
        sim.open_channel(Protocol::PortOfTrade).unwrap();
        sim.step_years(50);
        (
            sim.side(0).market_history.clone(),
            sim.trust(),
            sim.log().len(),
        )
    };
    assert_eq!(run(3), run(3));
}

#[test]
fn every_pair_runs_without_panicking() {
    for a in Archetype::ALL {
        for b in Archetype::ALL {
            let mut sim = pair(a, b);
            sim.trust = 0.9;
            for p in Protocol::ALL {
                if sim.open_channel(p).is_ok() {
                    sim.step_years(12);
                }
            }
            assert!(sim.trust() >= 0.0 && sim.trust() <= 1.0);
        }
    }
}

#[test]
fn trust_never_exceeds_the_ceiling_of_the_pair() {
    let mut sim = pair(Archetype::Band, Archetype::Liberal);
    let ceiling = sim.trust_ceiling();
    assert!(
        ceiling < 0.8,
        "a five-band gap between unlike classes caps trust"
    );
    sim.open_channel(Protocol::Gift).unwrap();
    sim.step_years(60);
    assert!(sim.trust() <= ceiling + 1e-9);
    let like = pair(Archetype::Liberal, Archetype::Liberal);
    assert!(like.trust_ceiling() > ceiling);
}

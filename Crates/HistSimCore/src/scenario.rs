//! The 1840–1991 vertical-slice scenario on the real map (Europe, Russia, East Asia, North America).

use crate::exchange::{Channel, ChannelProposal, Protocol, TradePolicy};
use crate::goods::Good;
use crate::regime::{Archetype, RegimeState};
use crate::rng::RngSplitMix;
use crate::world::{Laws, Polity, PolityId, Region, World};

/// Polity id of Great Britain.
pub const GREAT_BRITAIN: PolityId = 0;
/// Polity id of France.
pub const FRANCE: PolityId = 1;
/// Polity id of the United States.
pub const UNITED_STATES: PolityId = 2;
/// Polity id of the Russian Empire.
pub const RUSSIA: PolityId = 3;
/// Polity id of the Qing Empire.
pub const QING: PolityId = 4;
/// Polity id of Joseon.
pub const JOSEON: PolityId = 5;
/// Polity id of Tokugawa Japan.
pub const JAPAN: PolityId = 6;
/// Polity id of the Zomia highland peoples.
pub const ZOMIA: PolityId = 7;

struct PolitySpec {
    name: &'static str,
    color: (u8, u8, u8),
    order: Archetype,
    policy: TradePolicy,
    tech: f64,
    info: f64,
    specie: f64,
}

const POLITIES: [PolitySpec; 8] = [
    PolitySpec {
        name: "Great Britain",
        color: (220, 60, 60),
        order: Archetype::LiberalCapitalism,
        policy: TradePolicy::Open,
        tech: 2.0,
        info: 0.6,
        specie: 120.0,
    },
    PolitySpec {
        name: "France",
        color: (70, 110, 230),
        order: Archetype::LiberalCapitalism,
        policy: TradePolicy::Open,
        tech: 1.7,
        info: 0.55,
        specie: 80.0,
    },
    PolitySpec {
        name: "United States",
        color: (90, 170, 230),
        order: Archetype::LiberalCapitalism,
        policy: TradePolicy::Open,
        tech: 1.6,
        info: 0.5,
        specie: 50.0,
    },
    PolitySpec {
        name: "Russian Empire",
        color: (60, 170, 90),
        order: Archetype::Feudal,
        policy: TradePolicy::Open,
        tech: 1.0,
        info: 0.3,
        specie: 40.0,
    },
    PolitySpec {
        name: "Qing Empire",
        color: (230, 200, 60),
        order: Archetype::Tributary,
        policy: TradePolicy::PortOfTradeOnly,
        tech: 1.0,
        info: 0.3,
        specie: 200.0,
    },
    PolitySpec {
        name: "Joseon",
        color: (200, 120, 220),
        order: Archetype::Tributary,
        policy: TradePolicy::PortOfTradeOnly,
        tech: 0.8,
        info: 0.3,
        specie: 10.0,
    },
    PolitySpec {
        name: "Tokugawa Japan",
        color: (240, 140, 60),
        order: Archetype::Feudal,
        policy: TradePolicy::PortOfTradeOnly,
        tech: 1.0,
        info: 0.35,
        specie: 30.0,
    },
    PolitySpec {
        name: "Zomia Highlanders",
        color: (150, 150, 150),
        order: Archetype::Band,
        policy: TradePolicy::Closed,
        tech: 0.3,
        info: 0.1,
        specie: 0.0,
    },
];

/// (name, lat, lon, owner, population in millions, yields [grain, manufactures, luxury])
const REGIONS: [(&str, f64, f64, PolityId, f64, [f64; 3]); 22] = [
    ("London", 51.5, -0.1, GREAT_BRITAIN, 9.0, [0.8, 1.4, 0.3]),
    (
        "Manchester",
        53.5,
        -2.2,
        GREAT_BRITAIN,
        9.0,
        [0.8, 1.8, 0.2],
    ),
    ("Bengal", 23.0, 88.0, GREAT_BRITAIN, 30.0, [1.1, 0.6, 1.2]),
    ("Paris", 48.9, 2.3, FRANCE, 18.0, [1.0, 1.2, 0.6]),
    ("Lyon", 45.8, 4.8, FRANCE, 16.0, [1.0, 1.0, 0.9]),
    ("New York", 40.7, -74.0, UNITED_STATES, 9.0, [1.0, 1.2, 0.3]),
    (
        "Ohio Valley",
        39.9,
        -83.0,
        UNITED_STATES,
        8.0,
        [1.4, 0.6, 0.2],
    ),
    ("St. Petersburg", 59.9, 30.3, RUSSIA, 10.0, [0.8, 0.9, 0.2]),
    ("Moscow", 55.8, 37.6, RUSSIA, 18.0, [0.9, 0.8, 0.2]),
    ("Ukraine", 50.4, 30.5, RUSSIA, 16.0, [1.4, 0.4, 0.2]),
    ("Ural", 56.8, 60.6, RUSSIA, 10.0, [0.6, 1.2, 0.1]),
    ("Siberia", 55.0, 83.0, RUSSIA, 4.0, [0.6, 0.4, 0.3]),
    ("Beijing", 39.9, 116.4, QING, 70.0, [1.0, 0.8, 0.6]),
    ("Jiangnan", 31.2, 121.5, QING, 120.0, [1.3, 0.9, 1.3]),
    ("Canton", 23.1, 113.3, QING, 70.0, [1.1, 0.7, 1.2]),
    ("Sichuan", 30.7, 104.1, QING, 90.0, [1.2, 0.5, 0.8]),
    ("Manchuria", 43.9, 125.3, QING, 30.0, [1.1, 0.4, 0.3]),
    ("Hanseong", 37.6, 127.0, JOSEON, 9.0, [1.0, 0.6, 0.6]),
    ("Edo", 35.7, 139.7, JAPAN, 12.0, [1.0, 0.7, 0.6]),
    ("Kansai", 34.7, 135.5, JAPAN, 12.0, [1.1, 0.8, 0.8]),
    ("Nagasaki", 32.7, 129.9, JAPAN, 7.0, [0.9, 0.6, 0.7]),
    ("Highlands", 24.5, 99.0, ZOMIA, 2.0, [0.9, 0.2, 0.5]),
];

/// Builds the 1840 scenario with `player` as the player's polity.
pub fn build_1840(player: PolityId, seed: u64) -> World {
    let polities = POLITIES
        .iter()
        .map(|spec| {
            let plan = match spec.order {
                Archetype::Tributary | Archetype::Band => [0.7, 0.15, 0.15],
                _ => [0.6, 0.3, 0.1],
            };
            Polity {
                name: spec.name.to_string(),
                color: spec.color,
                regime: RegimeState::new(spec.order.prototype()),
                laws: Laws {
                    economic_order: spec.order,
                    trade_policy: spec.policy,
                },
                stocks: [0.0; 3],
                specie: spec.specie,
                prices: [1.0; 3],
                labor: plan,
                plan_targets: plan,
                production: [0.0; 3],
                satisfaction: [1.0; 3],
                stability: 0.6,
                tech: spec.tech,
                info_capacity: spec.info,
                agency: 30.0,
                crisis_months: 0,
                boom: 0.0,
            }
        })
        .collect();
    let regions = REGIONS
        .iter()
        .map(|(name, lat, lon, owner, population, yields)| Region {
            name: name.to_string(),
            lat: *lat,
            lon: *lon,
            owner: *owner,
            population: *population,
            yields: *yields,
            carrying_population: *population,
        })
        .collect();
    let mut world = World {
        year: 1840,
        month: 1,
        end_year: 1991,
        regions,
        polities,
        channels: Vec::new(),
        player,
        log: Vec::new(),
        rng: RngSplitMix::new(seed),
        next_channel_id: 0,
    };
    // Historical starting channels: Joseon's tribute to the Qing, and the Canton system.
    add_channel(
        &mut world,
        Protocol::Tribute,
        JOSEON,
        QING,
        (Good::Luxury, 0.5),
        (Good::Manufactures, 0.6),
    );
    add_channel(
        &mut world,
        Protocol::PortOfTrade,
        GREAT_BRITAIN,
        QING,
        (Good::Manufactures, 2.0),
        (Good::Luxury, 3.0),
    );
    add_channel(
        &mut world,
        Protocol::Market,
        UNITED_STATES,
        GREAT_BRITAIN,
        (Good::Grain, 2.0),
        (Good::Grain, 0.0),
    );
    // Warm-up month so that production and satisfaction figures are populated.
    for id in 0..world.polities.len() {
        world.polities[id].stocks = world.needs(id);
        world.polities[id].production = world.needs(id);
    }
    world.push_log(
        None,
        format!("January 1840. You lead {}.", world.polities[player].name),
    );
    world
}

fn add_channel(
    world: &mut World,
    protocol: Protocol,
    a: PolityId,
    b: PolityId,
    a_gives: (Good, f64),
    b_gives: (Good, f64),
) {
    let id = world.next_channel_id;
    world.next_channel_id += 1;
    world.channels.push(Channel {
        id,
        a,
        b,
        months_left: protocol.params().months,
        balance: 0.0,
        terms: ChannelProposal {
            protocol,
            a,
            b,
            a_gives,
            b_gives,
        },
    });
}

//! Simple heuristic AI for non-player polities: stabilize with lens verbs and trade to cover shortages.

use crate::exchange::{self, ChannelProposal, Protocol};
use crate::goods::Good;
use crate::verb::{self, Verb};
use crate::world::{PolityId, World};

/// Runs AI decisions for every non-player polity (staggered so each acts every few months).
pub fn run(world: &mut World) {
    let month_index = world.year as usize * 12 + world.month as usize;
    for id in 0..world.polities.len() {
        if id == world.player || (month_index + id) % 4 != 0 {
            continue;
        }
        stabilize(world, id);
        consider_reform(world, id);
        seek_trade(world, id);
    }
}

fn stabilize(world: &mut World, id: PolityId) {
    let p = &world.polities[id];
    if p.stability > 0.5 {
        return;
    }
    let archetype = p.regime.active;
    // The first lens verb of each archetype is its cheapest stabilizer or food source.
    let candidates = Verb::lens_verbs(archetype);
    for verb in candidates {
        if verb::perform(world, id, verb).is_ok() {
            break;
        }
    }
}

fn seek_trade(world: &mut World, id: PolityId) {
    let open_channels = world.channels.iter().filter(|c| c.a == id).count();
    if open_channels >= 3 {
        return;
    }
    let p = &world.polities[id];
    let Some(wanted) = Good::ALL.into_iter().min_by(|x, y| {
        (p.satisfaction[x.index()], p.stocks[x.index()])
            .partial_cmp(&(p.satisfaction[y.index()], p.stocks[y.index()]))
            .unwrap_or(std::cmp::Ordering::Equal)
    }) else {
        return;
    };
    let offered = Good::ALL
        .into_iter()
        .filter(|g| *g != wanted)
        .max_by(|x, y| p.stocks[x.index()].total_cmp(&p.stocks[y.index()]))
        .unwrap_or(Good::Grain);
    let offer_qty = (p.stocks[offered.index()] * 0.1).max(0.1);
    for partner in 0..world.polities.len() {
        if partner == id {
            continue;
        }
        let surplus = world.polities[partner].stocks[wanted.index()];
        if surplus <= 1.0 {
            continue;
        }
        for protocol in world.shared_protocols(id, partner) {
            if protocol == Protocol::Gift {
                continue;
            }
            let proposal = ChannelProposal {
                protocol,
                a: id,
                b: partner,
                a_gives: (offered, offer_qty),
                b_gives: (wanted, (surplus * 0.1).min(offer_qty * 1.5)),
            };
            let (gain_a, _) = exchange::evaluate(world, &proposal);
            if gain_a > 0.0 && exchange::propose(world, proposal).unwrap_or(false) {
                return;
            }
        }
    }
}

/// Reforms the legal code when the regime clearly no longer fits its circumstances.
fn consider_reform(world: &mut World, id: PolityId) {
    let p = &world.polities[id];
    if crate::world::fitness_penalty(p) < 0.2 || world.rng.next_f64() > 0.1 {
        return;
    }
    use crate::regime::Archetype;
    let target = match p.regime.active {
        Archetype::Band => Archetype::Tributary,
        Archetype::Tributary | Archetype::Feudal if p.regime.vector.society > 0.45 => {
            Archetype::LiberalCapitalism
        }
        Archetype::Tributary | Archetype::Feudal => return,
        Archetype::CentralPlanning => Archetype::LiberalCapitalism,
        Archetype::LiberalCapitalism => return,
    };
    let _ = verb::perform(world, id, Verb::EnactEconomicOrder(target));
    if world.polities[id].laws.trade_policy != crate::exchange::TradePolicy::Open {
        let _ = verb::perform(
            world,
            id,
            Verb::SetTradePolicy(crate::exchange::TradePolicy::Open),
        );
    }
}

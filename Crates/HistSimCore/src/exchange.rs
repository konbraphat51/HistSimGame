//! Inter-regime exchange: protocols, regime-specific valuation, channel negotiation and per-tick side effects.

use crate::goods::Good;
use crate::regime::{Archetype, MARKET};
use crate::rng::hash_signed;
use crate::world::{Polity, PolityId, World};

/// Trade-policy law acting as the gateway institution for protocols.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum TradePolicy {
    /// Only gifts and tribute.
    Closed,
    /// Foreign trade confined to a port of trade (and state clearing).
    PortOfTradeOnly,
    /// Open to currency-settled market trade.
    Open,
}

impl TradePolicy {
    /// All trade policies.
    pub const ALL: [TradePolicy; 3] = [
        TradePolicy::Closed,
        TradePolicy::PortOfTradeOnly,
        TradePolicy::Open,
    ];

    /// English display name.
    pub fn name(self) -> &'static str {
        match self {
            TradePolicy::Closed => "Closed",
            TradePolicy::PortOfTradeOnly => "Port of Trade Only",
            TradePolicy::Open => "Open Markets",
        }
    }
}

/// An exchange protocol between polities.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Protocol {
    Gift,
    Tribute,
    PortOfTrade,
    Market,
    Clearing,
}

/// Static parameters of a protocol.
#[derive(Debug, Clone, Copy)]
pub struct ProtocolParams {
    /// Share of shipped goods lost in transit.
    pub friction: f64,
    /// Technology diffusion rate.
    pub leakage: f64,
    /// Pull of each side's allocation mix toward the partner's.
    pub contamination: f64,
    /// Duration in months.
    pub months: u32,
}

impl Protocol {
    /// All protocols.
    pub const ALL: [Protocol; 5] = [
        Protocol::Gift,
        Protocol::Tribute,
        Protocol::PortOfTrade,
        Protocol::Market,
        Protocol::Clearing,
    ];

    /// English display name.
    pub fn name(self) -> &'static str {
        match self {
            Protocol::Gift => "Gift Exchange",
            Protocol::Tribute => "Tribute",
            Protocol::PortOfTrade => "Port of Trade",
            Protocol::Market => "Market (specie)",
            Protocol::Clearing => "Bilateral Clearing",
        }
    }

    /// Static parameters.
    pub fn params(self) -> ProtocolParams {
        match self {
            Protocol::Gift => ProtocolParams {
                friction: 0.0,
                leakage: 0.02,
                contamination: 0.05,
                months: 12,
            },
            Protocol::Tribute => ProtocolParams {
                friction: 0.05,
                leakage: 0.03,
                contamination: 0.05,
                months: 120,
            },
            // A port of trade quarantines contamination inside an enclave.
            Protocol::PortOfTrade => ProtocolParams {
                friction: 0.1,
                leakage: 0.02,
                contamination: 0.02,
                months: 60,
            },
            Protocol::Market => ProtocolParams {
                friction: 0.02,
                leakage: 0.08,
                contamination: 0.5,
                months: 60,
            },
            Protocol::Clearing => ProtocolParams {
                friction: 0.08,
                leakage: 0.04,
                contamination: 0.1,
                months: 60,
            },
        }
    }

    /// Whether this protocol requires the partner to return goods.
    pub fn is_two_way(self) -> bool {
        !matches!(self, Protocol::Gift | Protocol::Market)
    }

    /// Checks whether a polity can speak this protocol; the error explains why not.
    pub fn can_speak(self, polity: &Polity) -> Result<(), &'static str> {
        use Archetype as A;
        let policy = polity.laws.trade_policy;
        let archetype = polity.regime.active;
        match self {
            Protocol::Gift => Ok(()),
            Protocol::Tribute => match archetype {
                A::Band | A::Tributary | A::Feudal => Ok(()),
                _ => Err("Modern regimes do not recognize tributary hierarchy"),
            },
            Protocol::PortOfTrade => match archetype {
                A::Band => Err("A band has no port of trade"),
                _ if policy >= TradePolicy::PortOfTradeOnly => Ok(()),
                _ => Err("Trade policy is Closed"),
            },
            Protocol::Market => match archetype {
                A::Band => Err("A band has no money"),
                _ if policy == TradePolicy::Open => Ok(()),
                _ => Err("Requires the Open Markets trade policy"),
            },
            Protocol::Clearing => match archetype {
                A::CentralPlanning | A::LiberalCapitalism => Ok(()),
                _ => Err("Requires a state trading agency (Liberal or Planning)"),
            },
        }
    }
}

/// An offer to open a channel; `a` proposes to `b`.
#[derive(Debug, Clone, PartialEq)]
pub struct ChannelProposal {
    /// Protocol used.
    pub protocol: Protocol,
    /// Proposer.
    pub a: PolityId,
    /// Partner.
    pub b: PolityId,
    /// Good and monthly quantity that `a` ships.
    pub a_gives: (Good, f64),
    /// Good and monthly quantity that `b` ships (ignored for gift and market).
    pub b_gives: (Good, f64),
}

/// An open exchange relationship.
#[derive(Debug, Clone)]
pub struct Channel {
    /// Unique id.
    pub id: u64,
    /// Terms of the channel.
    pub terms: ChannelProposal,
    /// Proposer (copy of terms.a for convenience).
    pub a: PolityId,
    /// Partner (copy of terms.b).
    pub b: PolityId,
    /// Months remaining.
    pub months_left: u32,
    /// Clearing balance owed by `b` to `a` in accounting units (clearing only).
    pub balance: f64,
}

impl Channel {
    /// Total goods moved per month.
    pub fn monthly_volume(&self) -> f64 {
        self.terms.a_gives.1
            + if self.terms.protocol.is_two_way() {
                self.terms.b_gives.1
            } else {
                0.0
            }
    }
}

/// Value per unit of a good in a polity's own yardstick (no universal price exists).
pub fn unit_value(polity: &Polity, good: Good) -> f64 {
    let g = good.index();
    let shortage = 1.0 / (0.3 + polity.satisfaction[g]);
    match polity.regime.active {
        Archetype::LiberalCapitalism => polity.prices[g],
        Archetype::CentralPlanning => {
            let total: f64 = polity.plan_targets.iter().sum();
            let priority = polity.plan_targets[g] / total.max(1e-9) * 3.0;
            priority * shortage
        }
        Archetype::Tributary | Archetype::Feudal => {
            let prestige = if good == Good::Luxury { 1.5 } else { 1.0 };
            prestige * shortage
        }
        Archetype::Band => {
            let pref = [1.5, 1.2, 0.6];
            pref[g] * shortage
        }
    }
}

/// Value of one unit of specie in a polity's yardstick.
pub fn specie_value(polity: &Polity) -> f64 {
    match polity.regime.active {
        Archetype::Band => 0.1,
        Archetype::CentralPlanning => 1.5,
        Archetype::Tributary => 1.2,
        _ => 1.0,
    }
}

/// Market settlement price: specie per unit, the mean of both domestic prices.
pub fn market_price(world: &World, a: PolityId, b: PolityId, good: Good) -> f64 {
    (world.polities[a].prices[good.index()] + world.polities[b].prices[good.index()]) / 2.0
}

/// Monthly gains of (a, b), each measured in its own yardstick, including ideological aversion.
pub fn evaluate(world: &World, proposal: &ChannelProposal) -> (f64, f64) {
    let pa = &world.polities[proposal.a];
    let pb = &world.polities[proposal.b];
    let params = proposal.protocol.params();
    let (good_a, qty_a) = proposal.a_gives;
    let (good_b, qty_b) = proposal.b_gives;
    let received_b = qty_a * (1.0 - params.friction);
    let (mut gain_a, mut gain_b) = match proposal.protocol {
        Protocol::Gift => {
            // Gifts create obligation and trust; the giver values the bond.
            let bond = 0.4 * qty_a * unit_value(pa, good_a);
            (
                bond - qty_a * unit_value(pa, good_a) * 0.5,
                received_b * unit_value(pb, good_a),
            )
        }
        Protocol::Market => {
            let price = market_price(world, proposal.a, proposal.b, good_a);
            let paid = qty_a * price;
            (
                paid * specie_value(pa) - qty_a * unit_value(pa, good_a),
                received_b * unit_value(pb, good_a) - paid * specie_value(pb),
            )
        }
        Protocol::Tribute | Protocol::PortOfTrade | Protocol::Clearing => {
            let received_a = qty_b * (1.0 - params.friction);
            let mut ga = received_a * unit_value(pa, good_b) - qty_a * unit_value(pa, good_a);
            let mut gb = received_b * unit_value(pb, good_a) - qty_b * unit_value(pb, good_b);
            if proposal.protocol == Protocol::Tribute {
                // The suzerain (b) gains prestige; the vassal (a) gains protection and a trade license.
                gb += 0.3 * qty_a;
                ga += 0.2 * qty_a;
            }
            (ga, gb)
        }
    };
    gain_a -= contamination_aversion(pa, pb, proposal.protocol) * (qty_a + qty_b);
    gain_b -= contamination_aversion(pb, pa, proposal.protocol) * (qty_a + qty_b);
    (gain_a, gain_b)
}

/// Ideological cost a regime attaches to being contaminated by a partner through a protocol.
fn contamination_aversion(own: &Polity, partner: &Polity, protocol: Protocol) -> f64 {
    let distance = own.regime.vector.distance(&partner.regime.vector);
    let dislike = match own.regime.active {
        Archetype::CentralPlanning | Archetype::Tributary => 0.6,
        Archetype::Feudal => 0.3,
        _ => 0.1,
    };
    dislike * distance * protocol.params().contamination
}

/// The player's estimate of the partner's gain: true value plus noise shrinking with familiarity.
pub fn estimate_partner_gain(world: &World, proposal: &ChannelProposal) -> (f64, f64) {
    let (_, gain_b) = evaluate(world, proposal);
    let familiarity = world
        .channels
        .iter()
        .filter(|c| {
            (c.a == proposal.a && c.b == proposal.b) || (c.a == proposal.b && c.b == proposal.a)
        })
        .count() as f64;
    let sigma = gain_b.abs().max(1.0) * 0.6 / (1.0 + familiarity);
    let key = (proposal.a as u64) << 32 | proposal.b as u64 | (world.year as u64) << 40;
    (gain_b + sigma * 0.5 * hash_signed(key), sigma)
}

/// Why a proposal cannot be submitted, if anything.
pub fn validate(world: &World, proposal: &ChannelProposal) -> Result<(), String> {
    if proposal.a == proposal.b {
        return Err("Cannot trade with yourself".into());
    }
    for (who, id) in [("You", proposal.a), ("Partner", proposal.b)] {
        if let Err(reason) = proposal.protocol.can_speak(&world.polities[id]) {
            return Err(format!("{who}: {reason}"));
        }
    }
    if proposal.a_gives.1 <= 0.0 {
        return Err("Quantity must be positive".into());
    }
    Ok(())
}

/// Submits a proposal; the partner accepts when its own gain is positive. Returns whether a channel opened.
pub fn propose(world: &mut World, proposal: ChannelProposal) -> Result<bool, String> {
    validate(world, &proposal)?;
    let (_, gain_b) = evaluate(world, &proposal);
    let a_name = world.polities[proposal.a].name.clone();
    let b_name = world.polities[proposal.b].name.clone();
    if gain_b <= 0.0 {
        world.push_log(
            Some(proposal.a),
            format!(
                "{b_name} rejects the {} offer from {a_name}.",
                proposal.protocol.name()
            ),
        );
        return Ok(false);
    }
    let id = world.next_channel_id;
    world.next_channel_id += 1;
    world.push_log(
        Some(proposal.a),
        format!(
            "{a_name} and {b_name} open a {} channel.",
            proposal.protocol.name()
        ),
    );
    world.channels.push(Channel {
        id,
        a: proposal.a,
        b: proposal.b,
        months_left: proposal.protocol.params().months,
        balance: 0.0,
        terms: proposal,
    });
    Ok(true)
}

/// Closes a channel by id.
pub fn close(world: &mut World, id: u64) {
    world.channels.retain(|c| c.id != id);
}

/// Executes all channels for one month: flows, settlement, leakage and contamination.
pub fn run_channels(world: &mut World) {
    // Channels lapse when either side can no longer speak the protocol (e.g. after a revolution).
    let lapsed: Vec<u64> = world
        .channels
        .iter()
        .filter(|c| {
            c.terms.protocol.can_speak(&world.polities[c.a]).is_err()
                || c.terms.protocol.can_speak(&world.polities[c.b]).is_err()
        })
        .map(|c| c.id)
        .collect();
    for id in lapsed {
        close(world, id);
    }
    let mut expired = Vec::new();
    for index in 0..world.channels.len() {
        let channel = world.channels[index].clone();
        let terms = &channel.terms;
        let params = terms.protocol.params();
        let (good_a, qty_a) = terms.a_gives;
        let (good_b, qty_b) = terms.b_gives;
        let shipped_a = world.polities[channel.a].stocks[good_a.index()].min(qty_a);
        let mut shipped_b = 0.0;
        match terms.protocol {
            Protocol::Market => {
                let price = market_price(world, channel.a, channel.b, good_a);
                // The buyer can only buy what its specie reserve affords.
                let affordable =
                    (world.polities[channel.b].specie / price.max(1e-9)).min(shipped_a);
                world.polities[channel.a].stocks[good_a.index()] -= affordable;
                world.polities[channel.b].stocks[good_a.index()] +=
                    affordable * (1.0 - params.friction);
                world.polities[channel.b].specie -= affordable * price;
                world.polities[channel.a].specie += affordable * price;
            }
            Protocol::Gift => {
                world.polities[channel.a].stocks[good_a.index()] -= shipped_a;
                world.polities[channel.b].stocks[good_a.index()] += shipped_a;
            }
            Protocol::Tribute | Protocol::PortOfTrade | Protocol::Clearing => {
                shipped_b = world.polities[channel.b].stocks[good_b.index()].min(qty_b);
                world.polities[channel.a].stocks[good_a.index()] -= shipped_a;
                world.polities[channel.b].stocks[good_a.index()] +=
                    shipped_a * (1.0 - params.friction);
                world.polities[channel.b].stocks[good_b.index()] -= shipped_b;
                world.polities[channel.a].stocks[good_b.index()] +=
                    shipped_b * (1.0 - params.friction);
                if terms.protocol == Protocol::Clearing {
                    world.channels[index].balance += shipped_a - shipped_b;
                }
                if terms.protocol == Protocol::Tribute {
                    world.polities[channel.b].stability =
                        (world.polities[channel.b].stability + 0.002).min(1.0);
                }
            }
        }
        apply_side_effects(
            world,
            channel.a,
            channel.b,
            params.leakage,
            params.contamination,
            shipped_a + shipped_b,
        );
        world.channels[index].months_left = world.channels[index].months_left.saturating_sub(1);
        if world.channels[index].months_left == 0 {
            expired.push(channel.id);
        }
    }
    for id in expired {
        if let Some(channel) = world.channels.iter().find(|c| c.id == id) {
            let text = format!(
                "The {} channel between {} and {} expires.",
                channel.terms.protocol.name(),
                world.polities[channel.a].name,
                world.polities[channel.b].name
            );
            let a = channel.a;
            world.push_log(Some(a), text);
        }
        close(world, id);
    }
}

/// Technology leaks toward the laggard; allocation mixes pull toward each other in proportion to trade share.
fn apply_side_effects(
    world: &mut World,
    a: PolityId,
    b: PolityId,
    leakage: f64,
    contamination: f64,
    volume: f64,
) {
    let tech_gap = world.polities[a].tech - world.polities[b].tech;
    let transfer = tech_gap * leakage * 0.01;
    if transfer > 0.0 {
        world.polities[b].tech += transfer;
    } else {
        world.polities[a].tech -= transfer;
    }
    for (own, partner) in [(a, b), (b, a)] {
        let domestic: f64 = world.polities[own].production.iter().sum::<f64>().max(1e-9);
        let share = (volume / domestic).min(1.0);
        let partner_alloc = world.polities[partner].regime.vector.alloc;
        let rate = contamination * share * 0.05;
        let vector = &mut world.polities[own].regime.vector;
        for i in 0..3 {
            vector.alloc[i] += (partner_alloc[i] - vector.alloc[i]) * rate;
        }
        // Market trade enriches merchants, which strengthens society against the state.
        if partner_alloc[MARKET] > 0.5 {
            vector.society += rate * 0.5;
        }
        vector.normalize();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scenario;

    #[test]
    fn band_cannot_use_market() {
        let world = scenario::build_1840(0, 1);
        let band = world
            .polities
            .iter()
            .find(|p| p.regime.active == Archetype::Band)
            .unwrap();
        assert!(Protocol::Market.can_speak(band).is_err());
        assert!(Protocol::Gift.can_speak(band).is_ok());
    }

    #[test]
    fn market_trade_moves_specie() {
        let mut world = scenario::build_1840(0, 1);
        let (a, b) = (scenario::GREAT_BRITAIN, scenario::FRANCE);
        world.channels.clear();
        world.polities[a].stocks[Good::Manufactures.index()] = 100.0;
        let before = world.polities[a].specie;
        world.channels.push(Channel {
            id: 99,
            a,
            b,
            months_left: 5,
            balance: 0.0,
            terms: ChannelProposal {
                protocol: Protocol::Market,
                a,
                b,
                a_gives: (Good::Manufactures, 5.0),
                b_gives: (Good::Grain, 0.0),
            },
        });
        run_channels(&mut world);
        assert!(world.polities[a].specie > before);
    }
}

//! State of the exchange proposal form: which fields exist, how they are edited and the resulting proposal.

use histsim_core::exchange::{ChannelProposal, Protocol};
use histsim_core::goods::Good;
use histsim_core::world::{PolityId, World};

/// Smallest and largest monthly quantity the form accepts.
const QUANTITY_RANGE: (f64, f64) = (1.0, 9999.0);

/// An editable field of the form.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FormField {
    /// Trade partner.
    Partner,
    /// Exchange protocol.
    Protocol,
    /// Good the player ships.
    GiveGood,
    /// Monthly quantity the player ships.
    GiveQuantity,
    /// Good the partner ships back.
    GetGood,
    /// Monthly quantity the partner ships back.
    GetQuantity,
}

/// Editable proposal terms plus the focused field.
#[derive(Debug, Clone)]
pub struct ExchangeForm {
    /// Currently focused field.
    pub focus: FormField,
    partner_slot: usize,
    protocol_slot: usize,
    give_good: usize,
    give_quantity: f64,
    get_good: usize,
    get_quantity: f64,
}

impl Default for ExchangeForm {
    fn default() -> Self {
        Self {
            focus: FormField::Partner,
            partner_slot: 0,
            protocol_slot: 3,
            give_good: 0,
            give_quantity: 5.0,
            get_good: 1,
            get_quantity: 2.0,
        }
    }
}

impl ExchangeForm {
    /// Polities other than the player's, in id order.
    pub fn partners(world: &World) -> Vec<PolityId> {
        (0..world.polities.len())
            .filter(|id| *id != world.player)
            .collect()
    }

    /// Selected partner.
    pub fn partner(&self, world: &World) -> PolityId {
        let partners = Self::partners(world);
        partners[self.partner_slot % partners.len()]
    }

    /// Selected protocol.
    pub fn protocol(&self) -> Protocol {
        Protocol::ALL[self.protocol_slot]
    }

    /// Good the player ships.
    pub fn give_good(&self) -> Good {
        Good::ALL[self.give_good]
    }

    /// Monthly quantity the player ships.
    pub fn give_quantity(&self) -> f64 {
        self.give_quantity
    }

    /// Good the partner ships back.
    pub fn get_good(&self) -> Good {
        Good::ALL[self.get_good]
    }

    /// Monthly quantity the partner ships back.
    pub fn get_quantity(&self) -> f64 {
        self.get_quantity
    }

    /// Fields reachable with the current protocol (one-way protocols have no "get" side).
    pub fn fields(&self) -> Vec<FormField> {
        let mut fields = vec![
            FormField::Partner,
            FormField::Protocol,
            FormField::GiveGood,
            FormField::GiveQuantity,
        ];
        if self.protocol().is_two_way() {
            fields.push(FormField::GetGood);
            fields.push(FormField::GetQuantity);
        }
        fields
    }

    /// Moves focus by `step` fields, wrapping around.
    pub fn move_focus(&mut self, step: isize) {
        let fields = self.fields();
        let current = fields.iter().position(|f| *f == self.focus).unwrap_or(0) as isize;
        let next = (current + step).rem_euclid(fields.len() as isize);
        self.focus = fields[next as usize];
    }

    /// Changes the focused field by `steps` (choices cycle, quantities move by `steps` units).
    pub fn adjust(&mut self, steps: i32, partner_count: usize) {
        match self.focus {
            FormField::Partner => {
                self.partner_slot = cycle(self.partner_slot, steps, partner_count)
            }
            FormField::Protocol => {
                self.protocol_slot = cycle(self.protocol_slot, steps, Protocol::ALL.len())
            }
            FormField::GiveGood => self.give_good = cycle(self.give_good, steps, Good::ALL.len()),
            FormField::GetGood => self.get_good = cycle(self.get_good, steps, Good::ALL.len()),
            FormField::GiveQuantity => {
                self.give_quantity = clamp_quantity(self.give_quantity + steps as f64)
            }
            FormField::GetQuantity => {
                self.get_quantity = clamp_quantity(self.get_quantity + steps as f64)
            }
        }
    }

    /// Builds the proposal the form currently describes.
    pub fn proposal(&self, world: &World) -> ChannelProposal {
        ChannelProposal {
            protocol: self.protocol(),
            a: world.player,
            b: self.partner(world),
            a_gives: (self.give_good(), self.give_quantity),
            b_gives: if self.protocol().is_two_way() {
                (self.get_good(), self.get_quantity)
            } else {
                (Good::Grain, 0.0)
            },
        }
    }
}

fn cycle(current: usize, steps: i32, len: usize) -> usize {
    (current as i32 + steps).rem_euclid(len as i32) as usize
}

fn clamp_quantity(value: f64) -> f64 {
    value.clamp(QUANTITY_RANGE.0, QUANTITY_RANGE.1)
}

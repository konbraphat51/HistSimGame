//! Tradeable goods and per-good arrays.

/// A tradeable good.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Good {
    Grain,
    Manufactures,
    Luxury,
}

impl Good {
    /// All goods in index order.
    pub const ALL: [Good; 3] = [Good::Grain, Good::Manufactures, Good::Luxury];

    /// Index into per-good arrays.
    pub fn index(self) -> usize {
        match self {
            Good::Grain => 0,
            Good::Manufactures => 1,
            Good::Luxury => 2,
        }
    }

    /// English display name.
    pub fn name(self) -> &'static str {
        match self {
            Good::Grain => "Grain",
            Good::Manufactures => "Manufactures",
            Good::Luxury => "Luxury",
        }
    }
}

/// A value per good, indexed by [`Good::index`].
pub type GoodArray = [f64; 3];

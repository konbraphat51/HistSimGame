//! Continuous regime space, archetypes and the hysteretic archetype classifier.

/// Index of reciprocity in an allocation mix.
pub const RECIPROCITY: usize = 0;
/// Index of redistribution (command) in an allocation mix.
pub const REDISTRIBUTION: usize = 1;
/// Index of market exchange in an allocation mix.
pub const MARKET: usize = 2;

/// A point in regime space.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RegimeVector {
    /// Allocation mix over (reciprocity, redistribution, market); sums to 1.
    pub alloc: [f64; 3],
    /// Despotic power of the state over society (0..1).
    pub despotic: f64,
    /// Organized power of society to constrain the state (0..1).
    pub society: f64,
}

impl RegimeVector {
    /// Euclidean distance to another regime vector.
    pub fn distance(&self, other: &RegimeVector) -> f64 {
        let mut sum = 0.0;
        for i in 0..3 {
            sum += (self.alloc[i] - other.alloc[i]).powi(2);
        }
        sum += (self.despotic - other.despotic).powi(2);
        sum += (self.society - other.society).powi(2);
        sum.sqrt()
    }

    /// Moves this vector toward `target` by fraction `rate` and renormalizes.
    pub fn approach(&mut self, target: &RegimeVector, rate: f64) {
        for i in 0..3 {
            self.alloc[i] += (target.alloc[i] - self.alloc[i]) * rate;
        }
        self.despotic += (target.despotic - self.despotic) * rate;
        self.society += (target.society - self.society) * rate;
        self.normalize();
    }

    /// Adds `delta` to one allocation component and renormalizes.
    pub fn shift_alloc(&mut self, component: usize, delta: f64) {
        self.alloc[component] += delta;
        self.normalize();
    }

    /// Clamps all components and makes the allocation mix sum to 1.
    pub fn normalize(&mut self) {
        for a in &mut self.alloc {
            *a = a.max(0.0);
        }
        let total: f64 = self.alloc.iter().sum();
        if total > 0.0 {
            for a in &mut self.alloc {
                *a /= total;
            }
        } else {
            self.alloc = [1.0 / 3.0; 3];
        }
        self.despotic = self.despotic.clamp(0.0, 1.0);
        self.society = self.society.clamp(0.0, 1.0);
    }
}

/// A named basin in regime space; each archetype owns a governance lens.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Archetype {
    Band,
    Tributary,
    Feudal,
    LiberalCapitalism,
    CentralPlanning,
}

impl Archetype {
    /// All archetypes.
    pub const ALL: [Archetype; 5] = [
        Archetype::Band,
        Archetype::Tributary,
        Archetype::Feudal,
        Archetype::LiberalCapitalism,
        Archetype::CentralPlanning,
    ];

    /// English display name.
    pub fn name(self) -> &'static str {
        match self {
            Archetype::Band => "Band Egalitarianism",
            Archetype::Tributary => "Tributary Empire",
            Archetype::Feudal => "Feudal Polity",
            Archetype::LiberalCapitalism => "Liberal Capitalism",
            Archetype::CentralPlanning => "Central Planning",
        }
    }

    /// Prototype vector of the archetype's basin.
    pub fn prototype(self) -> RegimeVector {
        let (alloc, despotic, society) = match self {
            Archetype::Band => ([0.85, 0.10, 0.05], 0.05, 0.80),
            Archetype::Tributary => ([0.15, 0.65, 0.20], 0.80, 0.20),
            Archetype::Feudal => ([0.30, 0.40, 0.30], 0.45, 0.45),
            Archetype::LiberalCapitalism => ([0.10, 0.15, 0.75], 0.30, 0.75),
            Archetype::CentralPlanning => ([0.05, 0.85, 0.10], 0.85, 0.10),
        };
        RegimeVector {
            alloc,
            despotic,
            society,
        }
    }

    /// Returns the archetype whose prototype is nearest to `vector`.
    pub fn nearest(vector: &RegimeVector) -> Archetype {
        let mut best = Archetype::Band;
        let mut best_distance = f64::MAX;
        for archetype in Archetype::ALL {
            let distance = vector.distance(&archetype.prototype());
            if distance < best_distance {
                best = archetype;
                best_distance = distance;
            }
        }
        best
    }
}

/// Margin by which a challenger must be nearer than the active archetype.
pub const SWITCH_MARGIN: f64 = 0.08;
/// Consecutive ticks a challenger must hold the margin before the lens switches.
pub const SWITCH_TICKS: u32 = 6;

/// A polity's de facto regime position plus its hysteretic active archetype.
#[derive(Debug, Clone)]
pub struct RegimeState {
    /// De facto position in regime space.
    pub vector: RegimeVector,
    /// Archetype whose lens is currently active.
    pub active: Archetype,
    /// Current challenger and how many ticks it has held the margin.
    pub challenger: Option<(Archetype, u32)>,
}

impl RegimeState {
    /// Creates a state whose active archetype is the nearest one.
    pub fn new(vector: RegimeVector) -> Self {
        Self {
            active: Archetype::nearest(&vector),
            vector,
            challenger: None,
        }
    }

    /// Updates the active archetype with hysteresis; returns the new archetype on a switch.
    pub fn classify(&mut self) -> Option<Archetype> {
        let nearest = Archetype::nearest(&self.vector);
        if nearest == self.active {
            self.challenger = None;
            return None;
        }
        let gap = self.vector.distance(&self.active.prototype())
            - self.vector.distance(&nearest.prototype());
        if gap < SWITCH_MARGIN {
            self.challenger = None;
            return None;
        }
        let ticks = match self.challenger {
            Some((archetype, ticks)) if archetype == nearest => ticks + 1,
            _ => 1,
        };
        if ticks >= SWITCH_TICKS {
            self.active = nearest;
            self.challenger = None;
            Some(nearest)
        } else {
            self.challenger = Some((nearest, ticks));
            None
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn prototypes_classify_to_themselves() {
        for archetype in Archetype::ALL {
            assert_eq!(Archetype::nearest(&archetype.prototype()), archetype);
        }
    }

    #[test]
    fn switch_requires_sustained_margin() {
        let mut state = RegimeState::new(Archetype::Feudal.prototype());
        state.vector = Archetype::CentralPlanning.prototype();
        for _ in 0..SWITCH_TICKS - 1 {
            assert_eq!(state.classify(), None);
        }
        assert_eq!(state.classify(), Some(Archetype::CentralPlanning));
    }

    #[test]
    fn approach_keeps_alloc_normalized() {
        let mut v = Archetype::Band.prototype();
        v.approach(&Archetype::LiberalCapitalism.prototype(), 0.5);
        assert!((v.alloc.iter().sum::<f64>() - 1.0).abs() < 1e-9);
    }
}

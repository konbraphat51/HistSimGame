//! Map viewport presets that the player cycles through.

/// A named rectangle of the world map.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ViewPreset {
    /// Whole inhabited world.
    World,
    /// Europe and the Atlantic fringe.
    Europe,
    /// China, Korea, Japan and Southeast Asia.
    EastAsia,
}

impl ViewPreset {
    /// Returns the next preset in the cycle.
    pub fn next(self) -> Self {
        match self {
            ViewPreset::World => ViewPreset::Europe,
            ViewPreset::Europe => ViewPreset::EastAsia,
            ViewPreset::EastAsia => ViewPreset::World,
        }
    }

    /// Display label.
    pub fn label(self) -> &'static str {
        match self {
            ViewPreset::World => "World",
            ViewPreset::Europe => "Europe",
            ViewPreset::EastAsia => "East Asia",
        }
    }

    /// Longitude bounds (west, east) in degrees.
    pub fn lon_bounds(self) -> [f64; 2] {
        match self {
            ViewPreset::World => [-125.0, 150.0],
            ViewPreset::Europe => [-15.0, 50.0],
            ViewPreset::EastAsia => [90.0, 150.0],
        }
    }

    /// Latitude bounds (south, north) in degrees.
    pub fn lat_bounds(self) -> [f64; 2] {
        match self {
            ViewPreset::World => [-40.0, 80.0],
            ViewPreset::Europe => [32.0, 66.0],
            ViewPreset::EastAsia => [15.0, 55.0],
        }
    }

    /// Whether every region label is drawn (zoomed views have room for them).
    pub fn shows_all_labels(self) -> bool {
        self != ViewPreset::World
    }
}

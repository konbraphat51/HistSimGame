//! Fog of war: which regions the player's lens lets them see.

use histsim_core::regime::Archetype;
use histsim_core::world::World;

/// Radius in degrees within which a band perceives the land around its own regions.
pub const BAND_SIGHT_DEGREES: f64 = 25.0;

/// Indices of regions visible to the player; bands see only the neighborhood of their own regions.
pub fn visible_regions(world: &World) -> Vec<usize> {
    let player = world.player;
    if world.polities[player].regime.active != Archetype::Band {
        return (0..world.regions.len()).collect();
    }
    let own: Vec<_> = world.regions.iter().filter(|r| r.owner == player).collect();
    world
        .regions
        .iter()
        .enumerate()
        .filter(|(_, region)| {
            region.owner == player
                || own.iter().any(|mine| {
                    (mine.lat - region.lat).hypot(mine.lon - region.lon) <= BAND_SIGHT_DEGREES
                })
        })
        .map(|(index, _)| index)
        .collect()
}

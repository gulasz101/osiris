//! The city's figures as the palace tooltip shows them. The sim answers with plain
//! data on a palace tile; drawing it is the app's job (see `palace_tooltip.rs`).

use crate::buildings::kind;
use crate::world::World;

/// The city's unemployment and the four ratings the Pharaoh judges it by, as the
/// tooltip shows them (a Bevy resource or component later).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct CityStats {
    pub unemployment: i32,
    pub culture: i32,
    pub prosperity: i32,
    pub monument: i32,
    pub kingdom: i32,
}

impl World {
    /// The city's stats when a palace of `kind::PALACES` stands on `(x, y)`, and
    /// nothing on any other tile or off the map.
    pub fn palace_stats_at(&self, x: i32, y: i32) -> Option<CityStats> {
        let id = self.map.building.at_or(x, y, 0);
        let b = self.buildings.get(id)?;
        kind::PALACES.contains(&b.kind).then_some(CityStats {
            unemployment: self.unemployment,
            culture: self.ratings.culture,
            prosperity: self.ratings.prosperity,
            monument: self.ratings.monument,
            kingdom: self.ratings.kingdom,
        })
    }
}

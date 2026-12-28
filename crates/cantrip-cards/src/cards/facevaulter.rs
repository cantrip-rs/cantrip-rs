use cantrip_api::*;
use cantrip_mechanics::{behold, effects};
use cantrip_oracle as oracle;

/// "{B}, Sacrifice a Goblin: This creature gets +2/+2 until end of turn." Any Goblin you control may be sacrificed, this creature
/// included (CR 701.21a); the {B} is paid as the cost (CR 118.3).
pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{B}").and(sacrifice(1, behold::goblin)),
        effects::this_gets::<2, 2>,
        "{B}, Sacrifice a Goblin: This creature gets +2/+2 until end of turn.",
    )],
    ..oracle::FACEVAULTER
};

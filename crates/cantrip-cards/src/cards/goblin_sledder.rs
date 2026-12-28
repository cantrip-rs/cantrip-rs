use cantrip_api::*;
use cantrip_mechanics::{behold, effects, targets};
use cantrip_oracle as oracle;

/// "Sacrifice a Goblin: Target creature gets +1/+1 until end of turn." Any Goblin you control may be sacrificed, this creature
/// included (CR 701.21a); the ability then resolves without its source (CR 113.7a).
pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        sacrifice(1, behold::goblin),
        effects::target_creature_gets::<1, 1>,
        "Sacrifice a Goblin: Target creature gets +1/+1 until end of turn.",
    )
    .targets(&[targets::CREATURE])],
    ..oracle::GOBLIN_SLEDDER
};

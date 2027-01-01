use cantrip_api::*;
use cantrip_mechanics::{effects, morph, triggers};
use cantrip_oracle as oracle;

/// "At the beginning of your upkeep, sacrifice a creature other than this creature. If you can't, this creature deals 7 damage
/// to you." (CR 603.2, 608.2d, 701.21a): another creature must be sacrificed if there is one. Morph (CR 702.37).
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOUR_UPKEEP,
        effects::sacrifice_another_creature_or_be_dealt::<7>,
        "At the beginning of your upkeep, sacrifice a creature other than this creature. If you can't, this creature deals 7 damage to you.",
    )],
    ways: &[morph::way(Cost::mana(mana("{B}{B}{B}{B}")), "Morph {B}{B}{B}{B}")],
    ..oracle::LIEGE_OF_THE_PIT
};

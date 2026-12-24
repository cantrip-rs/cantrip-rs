use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        SACRIFICE_THIS,
        effects::return_each_target_to_hand,
        "Sacrifice this creature: Return up to two target creatures to their owners' hands. Activate only during your upkeep.",
    )
    .targets(&[targets::CREATURE.between(0, 2)])
    .condition(cantrip_mechanics::your_upkeep)],
    ..oracle::AVEN_AUGUR
};

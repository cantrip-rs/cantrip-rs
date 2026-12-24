use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        SACRIFICE_THIS,
        effects::return_first_target_to_hand,
        "Sacrifice this creature: Return target creature you control to its owner's hand.",
    )
    .targets(&[targets::CREATURE_YOU_CONTROL])],
    ..oracle::KAMI_OF_TWISTED_REFLECTION
};

use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{3}").and(return_to_hand(3, targets::filters::land)),
        effects::return_first_target_to_hand,
        "{3}, Return three lands you control to their owner's hand: Return target creature to its owner's hand.",
    )
    .targets(&[targets::CREATURE])],
    ..oracle::SORATAMI_MIRROR_MAGE
};

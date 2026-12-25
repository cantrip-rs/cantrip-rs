use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{1}{U}").and(SACRIFICE_THIS),
        effects::return_first_target_to_hand,
        "{1}{U}, Sacrifice this creature: Return target creature to its owner's hand.",
    )
    .targets(&[targets::CREATURE])],
    ..oracle::NEUROK_REPLICA
};

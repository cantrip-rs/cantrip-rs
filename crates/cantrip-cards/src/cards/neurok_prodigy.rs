use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        discard(1, targets::filters::artifact),
        effects::return_this_to_hand,
        "Discard an artifact card: Return this creature to its owner's hand.",
    )],
    ..oracle::NEUROK_PRODIGY
};

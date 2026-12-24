use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{U}").and(TAP),
        effects::return_first_target_to_hand,
        "{U}, {T}: Return target permanent you control to its owner's hand.",
    )
    .targets(&[targets::PERMANENT_YOU_CONTROL])],
    ..oracle::VEDALKEN_MASTERMIND
};

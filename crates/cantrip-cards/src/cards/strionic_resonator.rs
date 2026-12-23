use cantrip_api::*;
use cantrip_mechanics::{copy, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{2}").and(TAP),
        copy::copy_target_ability,
        "{2}, {T}: Copy target triggered ability you control. You may choose new targets for the copy.",
    )
    .targets(&[targets::YOUR_TRIGGERED_ABILITY])],
    ..oracle::STRIONIC_RESONATOR
};

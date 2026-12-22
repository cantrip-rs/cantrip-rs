use cantrip_api::*;
use cantrip_mechanics::{effects, targets, unearth};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(TAP, effects::damage_first_target::<1>, "{T}: This creature deals 1 damage to any target.").targets(&[targets::ANY]),
        unearth::ability(mana("{1}{R}"), "Unearth {1}{R}"),
    ],
    delayed: &[unearth::EXILE],
    ..oracle::VITHIAN_STINGER
};

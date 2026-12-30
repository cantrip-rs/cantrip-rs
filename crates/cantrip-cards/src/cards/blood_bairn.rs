use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        Cost::sacrifice(1, targets::filters::another_creature),
        effects::this_gets::<2, 2>,
        "Sacrifice another creature: This creature gets +2/+2 until end of turn.",
    )],
    ..oracle::BLOOD_BAIRN
};

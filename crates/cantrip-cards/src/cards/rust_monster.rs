use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        Cost::sacrifice(1, targets::filters::artifact),
        effects::this_gets::<2, 0>,
        "Sacrifice an artifact: This creature gets +2/+0 until end of turn.",
    )],
    ..oracle::RUST_MONSTER
};

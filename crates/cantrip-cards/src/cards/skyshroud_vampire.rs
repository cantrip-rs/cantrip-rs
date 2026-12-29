use cantrip_api::*;
use cantrip_mechanics::{effects, targets::filters};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        discard(1, filters::creature),
        effects::this_gets::<2, 2>,
        "Discard a creature card: This creature gets +2/+2 until end of turn.",
    )],
    ..oracle::SKYSHROUD_VAMPIRE
};

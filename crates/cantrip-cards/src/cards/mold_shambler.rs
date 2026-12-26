use cantrip_api::*;
use cantrip_mechanics::kicker::was_kicked;
use cantrip_mechanics::triggers::THIS_ENTERS;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    kicker: kicker(mana("{1}{G}")),
    abilities: &[triggered(
        THIS_ENTERS,
        effects::destroy_first_target,
        "When this creature enters, if it was kicked, destroy target noncreature permanent.",
    )
    .targets(&[targets::NONCREATURE_PERMANENT])
    .condition(was_kicked)],
    ..oracle::MOLD_SHAMBLER
};

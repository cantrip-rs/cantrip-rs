use cantrip_api::*;
use cantrip_mechanics::{fabricate, statics, tokens};
use cantrip_oracle as oracle;

pub static EXTRA: &[&CardDef] = &[&tokens::SERVO];

pub static CARD: CardDef = CardDef {
    abilities: &[fabricate::TRIGGER_2],
    statics: &[static_ability(
        Layer::PtModify,
        statics::other_creatures_you_control,
        statics::plus_pt::<1, 1>,
        "Other creatures you control get +1/+1.",
    )],
    ..oracle::ANGEL_OF_INVENTION
};

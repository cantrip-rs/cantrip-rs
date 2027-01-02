use cantrip_api::*;
use cantrip_mechanics::{effects, statics, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    statics: &[static_ability(Layer::PtModify, statics::other_creatures_you_control, statics::plus_pt::<1, 0>, "Other creatures you control get +1/+0.")],
    abilities: &[triggered(
        triggers::NONTOKEN_CREATURE_YOU_CONTROL_DIES,
        effects::damage_first_target::<1>,
        "Whenever a nontoken creature you control dies, Judith deals 1 damage to any target.",
    )
    .targets(&[targets::ANY])],
    ..oracle::JUDITH_THE_SCOURGE_DIVA
};

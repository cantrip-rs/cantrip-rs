use cantrip_api::*;
use cantrip_mechanics::{statics, werewolves};
use cantrip_oracle as oracle;

pub static BACK: CardDef = CardDef {
    statics: &[static_ability(Layer::PtModify, statics::attacking_creatures_you_control, statics::plus_pt::<3, 0>, "Attacking creatures you control get +3/+0.")],
    abilities: &[werewolves::TRANSFORM_AFTER_TWO_SPELLS],
    ..oracle::WILDBLOOD_PACK
};

pub static CARD: CardDef = CardDef {
    statics: &[static_ability(Layer::PtModify, statics::attacking_creatures_you_control, statics::plus_pt::<1, 0>, "Attacking creatures you control get +1/+0.")],
    abilities: &[werewolves::TRANSFORM_AFTER_NO_SPELLS],
    back: Some(&BACK),
    ..oracle::INSTIGATOR_GANG
};

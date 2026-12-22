use cantrip_api::*;
use cantrip_mechanics::statics::other_creatures_you_control;
use cantrip_mechanics::statics::plus_pt;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    statics: &[
        static_ability(Layer::PtModify, other_creatures_you_control, plus_pt::<1, 1>, "Other creatures you control get +1/+1."),
    ],
    ..oracle::KONGMING_SLEEPING_DRAGON
};

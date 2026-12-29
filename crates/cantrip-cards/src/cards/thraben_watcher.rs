use cantrip_api::*;
use cantrip_mechanics::statics::{self, have_vigilance, plus_pt};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    statics: &[
        static_ability(Layer::Ability, statics::other_nontoken_creatures_you_control, have_vigilance, "Other nontoken creatures you control get +1/+1 and have vigilance."),
        static_ability(Layer::PtModify, statics::other_nontoken_creatures_you_control, plus_pt::<1, 1>, "Other nontoken creatures you control get +1/+1 and have vigilance.").continues(),
    ],
    ..oracle::THRABEN_WATCHER
};

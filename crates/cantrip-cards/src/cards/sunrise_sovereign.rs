use cantrip_api::*;
use cantrip_mechanics::{lands, statics};
use cantrip_oracle as oracle;

const TEXT: &str = "Other Giant creatures you control get +2/+2 and have trample.";

pub static CARD: CardDef = CardDef {
    statics: &[
        static_ability(Layer::Ability, statics::other_creatures_of_subtype_you_control::<{ lands::sub(Subtype::Giant) }>, statics::have_trample, TEXT),
        static_ability(Layer::PtModify, statics::other_creatures_of_subtype_you_control::<{ lands::sub(Subtype::Giant) }>, statics::plus_pt::<2, 2>, TEXT).continues(),
    ],
    ..oracle::SUNRISE_SOVEREIGN
};

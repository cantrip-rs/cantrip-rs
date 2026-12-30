use cantrip_api::*;
use cantrip_mechanics::{lands, statics};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    statics: &[static_ability(
        Layer::Ability,
        statics::other_of_subtype_you_control::<{ lands::sub(Subtype::Knight) }>,
        statics::have_horsemanship,
        "Other Knights you control have horsemanship.",
    )],
    ..oracle::HERALD_OF_HOOFBEATS
};

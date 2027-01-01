use cantrip_api::*;
use cantrip_mechanics::{lands, statics, tokens};
use cantrip_oracle as oracle;

/// "Other Dinosaurs you control get +1/+1." (CR 613.4c, 205.3m). "{5}{G}: Create a 3/3 green Dinosaur creature token with
/// trample." (CR 111.1, 702.19).
pub static CARD: CardDef = CardDef {
    statics: &[static_ability(
        Layer::PtModify,
        statics::other_of_subtype_you_control::<{ lands::sub(Subtype::Dinosaur) }>,
        statics::plus_pt::<1, 1>,
        "Other Dinosaurs you control get +1/+1.",
    )],
    abilities: &[ability(
        cost("{5}{G}"),
        tokens::create_a_green_dinosaur_trample,
        "{5}{G}: Create a 3/3 green Dinosaur creature token with trample.",
    )],
    ..oracle::THUNDERING_SPINEBACK
};

pub static EXTRA: &[&CardDef] = &[&tokens::GREEN_DINOSAUR_TRAMPLE];

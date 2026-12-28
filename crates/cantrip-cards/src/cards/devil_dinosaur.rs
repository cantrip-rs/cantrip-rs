use cantrip_api::*;
use cantrip_mechanics::lands;
use cantrip_mechanics::statics::{have_hexproof, other_of_subtype_you_control, plus_pt};
use cantrip_oracle as oracle;

const TEXT: &str = "Other Dinosaurs you control get +1/+1 and have hexproof.";

pub static CARD: CardDef = CardDef {
    // One effect in two layers (CR 613.6): hexproof in layer 6, then +1/+1 in layer 7c. "Dinosaurs", not "Dinosaur
    // creatures": a Dinosaur permanent that is no creature has hexproof too.
    statics: &[
        static_ability(Layer::Ability, other_of_subtype_you_control::<{ lands::sub(Subtype::Dinosaur) }>, have_hexproof, TEXT),
        static_ability(Layer::PtModify, other_of_subtype_you_control::<{ lands::sub(Subtype::Dinosaur) }>, plus_pt::<1, 1>, TEXT).continues(),
    ],
    ..oracle::DEVIL_DINOSAUR
};

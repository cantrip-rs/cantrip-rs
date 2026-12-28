use cantrip_api::*;
use cantrip_mechanics::statics::{have_flying_and_haste, other_of_subtype_you_control, plus_pt};
use cantrip_mechanics::{lands, mayhem};
use cantrip_oracle as oracle;

const TEXT: &str = "Other Villains you control get +2/+2 and have flying and haste.";

pub static CARD: CardDef = CardDef {
    // One effect in two layers (CR 613.6). "Villains", not "Villain creatures".
    statics: &[
        static_ability(Layer::Ability, other_of_subtype_you_control::<{ lands::sub(Subtype::Villain) }>, have_flying_and_haste, TEXT),
        static_ability(Layer::PtModify, other_of_subtype_you_control::<{ lands::sub(Subtype::Villain) }>, plus_pt::<2, 2>, TEXT).continues(),
    ],
    ways: &[mayhem::way(mana("{3}{U}{R}"), "Mayhem {3}{U}{R}")],
    ..oracle::THE_SQUADRON_SINISTER
};

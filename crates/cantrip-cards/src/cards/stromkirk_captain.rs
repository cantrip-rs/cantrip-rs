use cantrip_api::*;
use cantrip_mechanics::lands;
use cantrip_mechanics::statics::{have_first_strike, other_creatures_of_subtype_you_control, plus_pt};
use cantrip_oracle as oracle;

/// "Other Vampire creatures you control get +1/+1 and have first strike." One static ability in two layers (CR 613.6):
/// first strike in layer 6 (CR 613.1f, 702.7), +1/+1 in layer 7c (CR 613.4c), to the same objects: every other creature its
/// controller controls that is a Vampire as the layers have it so far, the type read through the words of this card's text
/// (CR 612). Its own first strike is the printed keyword.
const TEXT: &str = "Other Vampire creatures you control get +1/+1 and have first strike.";

pub static CARD: CardDef = CardDef {
    statics: &[
        static_ability(Layer::Ability, other_creatures_of_subtype_you_control::<{ lands::sub(Subtype::Vampire) }>, have_first_strike, TEXT),
        static_ability(Layer::PtModify, other_creatures_of_subtype_you_control::<{ lands::sub(Subtype::Vampire) }>, plus_pt::<1, 1>, TEXT).continues(),
    ],
    ..oracle::STROMKIRK_CAPTAIN
};

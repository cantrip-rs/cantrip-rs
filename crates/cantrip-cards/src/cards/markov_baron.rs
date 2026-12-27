use cantrip_api::*;
use cantrip_mechanics::statics::{other_of_subtype_you_control, plus_pt};
use cantrip_mechanics::lands;
use cantrip_oracle as oracle;

/// "Other Vampires you control get +1/+1." (CR 613.4c, 205.3m): a static ability of the PtModify layer that affects every other
/// permanent its controller controls that the earlier layers made a Vampire, the type read through the words of the card's text
/// (CR 612.2). Markov Baron itself and another player's Vampires are not affected. Convoke and lifelink come from the content
/// JSON; "Madness {2}{B}" (CR 702.35a) is the madness cost.
pub static CARD: CardDef = CardDef {
    statics: &[static_ability(
        Layer::PtModify,
        other_of_subtype_you_control::<{ lands::sub(Subtype::Vampire) }>,
        plus_pt::<1, 1>,
        "Other Vampires you control get +1/+1.",
    )],
    madness: Some(mana("{2}{B}")),
    ..oracle::MARKOV_BARON
};

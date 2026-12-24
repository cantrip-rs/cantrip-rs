use cantrip_api::*;
use cantrip_mechanics::statics::{have_flying, other_of_subtype_you_control, plus_pt};
use cantrip_mechanics::{encore, lands};
use cantrip_oracle as oracle;

/// "Other Merfolk you control get +1/+0 and have flying." One static ability, one effect in two layers (CR 613.6): flying in
/// layer 6 (CR 613.1f), +1/+0 in layer 7c (CR 613.4c) to the same objects.
const TEXT: &str = "Other Merfolk you control get +1/+0 and have flying.";

pub static CARD: CardDef = CardDef {
    abilities: &[encore::ability(
        mana("{5}{U}{U}"),
        "Encore {5}{U}{U} ({5}{U}{U}, Exile this card from your graveyard: For each opponent, create a token copy that attacks that opponent this turn if able. They gain haste. Sacrifice them at the beginning of the next end step. Activate only as a sorcery.)",
    )],
    statics: &[
        static_ability(Layer::Ability, other_of_subtype_you_control::<{ lands::sub(Subtype::Merfolk) }>, have_flying, TEXT),
        static_ability(Layer::PtModify, other_of_subtype_you_control::<{ lands::sub(Subtype::Merfolk) }>, plus_pt::<1, 0>, TEXT).continues(),
    ],
    delayed: &[encore::SACRIFICE],
    ..oracle::MIST_DANCER
};

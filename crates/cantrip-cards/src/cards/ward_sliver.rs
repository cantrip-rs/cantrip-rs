use cantrip_api::*;
use cantrip_mechanics::{effects, lands, protection, statics};
use cantrip_oracle as oracle;

/// "All Slivers have protection from the chosen color" (CR 702.16a, layer 6): the color chosen as the Ward Sliver entered.
pub static CARD: CardDef = CardDef {
    enters: Some(effects::enters_choosing_a_color),
    statics: &[static_ability(
        Layer::Ability,
        statics::all_of_subtype::<{ lands::sub(Subtype::Sliver) }>,
        protection::from_chosen_color_apply,
        "All Slivers have protection from the chosen color.",
    )],
    ..oracle::WARD_SLIVER
};

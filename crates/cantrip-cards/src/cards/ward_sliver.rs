use cantrip_api::*;
use cantrip_mechanics::{effects, lands, statics};
use cantrip_oracle as oracle;

/// "All Slivers have protection from the chosen color" (CR 702.16a, layer 6): the color chosen as the Ward Sliver entered,
/// read off that permanent. Nothing while no color is chosen.
fn all_slivers_have_protection_from_the_chosen_color(view: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    if let Some(color) = view.state().chosen_color(view.linked_to(source)) {
        chars.protection = chars.protection.with(color);
    }
}

pub static CARD: CardDef = CardDef {
    enters: Some(effects::enters_choosing_a_color),
    statics: &[static_ability(
        Layer::Ability,
        statics::all_of_subtype::<{ lands::sub(Subtype::Sliver) }>,
        all_slivers_have_protection_from_the_chosen_color,
        "All Slivers have protection from the chosen color.",
    )],
    ..oracle::WARD_SLIVER
};

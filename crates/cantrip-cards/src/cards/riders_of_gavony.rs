use cantrip_api::*;
use cantrip_mechanics::{chosen_type, lands, statics};
use cantrip_oracle as oracle;

/// "Human creatures you control have protection from creatures of the chosen type." (CR 702.16a, 613.1f, layer 6): the creature
/// type chosen as the Riders entered (CR 614.12a, 607.2d) joins the protection from subtypes of each Human the source's
/// controller controls. Nothing while no type is chosen (it entered with its abilities lost, CR 614.12).
fn human_protection_from_chosen_type(view: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    if let Some(chosen) = view.state().chosen_subtype(view.linked_to(source)) {
        chars.protection_subtypes = chars.protection_subtypes.with(chosen);
    }
}

pub static CARD: CardDef = CardDef {
    enters: Some(chosen_type::enters_choosing_a_creature_type),
    statics: &[static_ability(
        Layer::Ability,
        statics::your_creatures_of_subtype::<{ lands::sub(Subtype::Human) }>,
        human_protection_from_chosen_type,
        "Human creatures you control have protection from creatures of the chosen type.",
    )],
    ..oracle::RIDERS_OF_GAVONY
};

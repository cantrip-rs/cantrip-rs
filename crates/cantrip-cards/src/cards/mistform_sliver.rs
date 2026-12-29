use cantrip_api::*;
use cantrip_mechanics::{chosen_type, lands, statics};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    delayed: &[ability(
        cost("{1}"),
        chosen_type::this_becomes_the_creature_type_of_your_choice_in_addition,
        "{1}: This permanent becomes the creature type of your choice in addition to its other types until end of turn.",
    )],
    statics: &[static_ability(
        Layer::Ability,
        statics::all_of_subtype::<{ lands::sub(Subtype::Sliver) }>,
        statics::grant_delayed_ability,
        "All Slivers have \"{1}: This permanent becomes the creature type of your choice in addition to its other types until end of turn.\"",
    )],
    ..oracle::MISTFORM_SLIVER
};

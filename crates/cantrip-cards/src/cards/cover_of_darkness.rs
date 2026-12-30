use cantrip_api::*;
use cantrip_mechanics::chosen_type::{creatures_of_chosen_type, enters_choosing_a_creature_type};
use cantrip_mechanics::statics;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    enters: Some(enters_choosing_a_creature_type),
    statics: &[static_ability(
        Layer::Ability,
        creatures_of_chosen_type,
        statics::have_fear,
        "Creatures of the chosen type have fear. (They can't be blocked except by artifact creatures and/or black creatures.)",
    )],
    ..oracle::COVER_OF_DARKNESS
};

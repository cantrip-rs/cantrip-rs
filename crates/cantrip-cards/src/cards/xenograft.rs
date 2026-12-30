use cantrip_api::*;
use cantrip_mechanics::chosen_type::{add_chosen_type, enters_choosing_a_creature_type};
use cantrip_mechanics::statics::your_creatures;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    enters: Some(enters_choosing_a_creature_type),
    statics: &[static_ability(Layer::Type, your_creatures, add_chosen_type, "Each creature you control is the chosen type in addition to its other types.")],
    ..oracle::XENOGRAFT
};

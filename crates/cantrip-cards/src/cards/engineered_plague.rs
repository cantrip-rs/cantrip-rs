use cantrip_api::*;
use cantrip_mechanics::chosen_type::{creatures_of_chosen_type, enters_choosing_a_creature_type};
use cantrip_mechanics::statics::plus_pt;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    enters: Some(enters_choosing_a_creature_type),
    statics: &[static_ability(Layer::PtModify, creatures_of_chosen_type, plus_pt::<-1, -1>, "All creatures of the chosen type get -1/-1.")],
    ..oracle::ENGINEERED_PLAGUE
};

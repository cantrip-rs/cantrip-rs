use cantrip_api::*;
use cantrip_mechanics::chosen_type::{creatures_of_chosen_type, enters_choosing_a_creature_type};
use cantrip_mechanics::statics::{plus_pt, your_opponents_creatures};
use cantrip_oracle as oracle;

/// "Creatures of the chosen type your opponents control get -1/-1" (CR 205.3m, 102.3).
fn opponents_creatures_of_chosen_type(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    creatures_of_chosen_type(q, source, affected, so_far) && your_opponents_creatures(q, source, affected, so_far)
}

pub static CARD: CardDef = CardDef {
    enters: Some(enters_choosing_a_creature_type),
    statics: &[static_ability(Layer::PtModify, opponents_creatures_of_chosen_type, plus_pt::<-1, -1>, "Creatures of the chosen type your opponents control get -1/-1.")],
    ..oracle::PLAGUE_ENGINEER
};

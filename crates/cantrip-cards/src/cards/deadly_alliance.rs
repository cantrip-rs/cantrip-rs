use cantrip_api::*;
use cantrip_mechanics::{cost_reduction, effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    own_cost_changes: &[cost_reduction::for_each_creature_in_your_party],
    spell: spell(&[targets::CREATURE_OR_PLANESWALKER], effects::destroy_first_target),
    ..oracle::DEADLY_ALLIANCE
};

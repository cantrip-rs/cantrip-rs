use cantrip_api::*;
use cantrip_mechanics::{cost_reduction, effects};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    own_cost_changes: &[cost_reduction::for_each_creature_in_your_party],
    spell: spell(&[], effects::gain_life_then_draw::<3, 3>),
    ..oracle::SPOILS_OF_ADVENTURE
};

use cantrip_api::*;
use cantrip_mechanics::{cost_reduction, foretell};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[foretell::ABILITY],
    cost_changes: &[cost_reduction::spells_you_cast_from_outside_your_hand_cost_less::<2>],
    foretell: Some(mana("{4}{U}")),
    ..oracle::SAGE_OF_THE_BEYOND
};

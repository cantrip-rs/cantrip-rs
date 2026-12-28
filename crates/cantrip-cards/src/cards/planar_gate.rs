use cantrip_api::*;
use cantrip_mechanics::cost_reduction;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    cost_changes: &[cost_reduction::creature_spells_you_cast_cost_less::<2>],
    ..oracle::PLANAR_GATE
};

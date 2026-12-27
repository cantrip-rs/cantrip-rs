use cantrip_api::*;
use cantrip_mechanics::{cost_reduction, devoid};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    colors: devoid::COLORS,
    cost_changes: &[cost_reduction::colorless_spells_you_cast_cost_less::<1>],
    ..oracle::HERALD_OF_KOZILEK
};

use cantrip_api::*;
use cantrip_mechanics::statics::have_haste;
use cantrip_mechanics::{cost_reduction, lands, statics};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    cost_changes: &[cost_reduction::subtype_spells_you_cast::<1, { lands::sub(Subtype::Goblin) }>],
    statics: &[static_ability(
        Layer::Ability,
        statics::your_of_subtype::<{ lands::sub(Subtype::Goblin) }>,
        have_haste,
        "Goblins you control have haste.",
    )],
    ..oracle::GOBLIN_WARCHIEF
};

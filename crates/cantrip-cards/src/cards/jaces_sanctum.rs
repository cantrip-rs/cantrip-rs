use cantrip_api::*;
use cantrip_mechanics::{cost_reduction, effects, triggers::INSTANT_OR_SORCERY_YOU_CAST};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        INSTANT_OR_SORCERY_YOU_CAST,
        effects::scry_one,
        "Whenever you cast an instant or sorcery spell, scry 1.",
    )],
    cost_changes: &[cost_reduction::instants_and_sorceries_you_cast_cost_less::<1>],
    ..oracle::JACES_SANCTUM
};

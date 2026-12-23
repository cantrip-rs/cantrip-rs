use cantrip_api::*;
use cantrip_mechanics::{cost_reduction, effects, triggers::CREATURE_SPELL_YOU_CAST};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    cost_changes: &[cost_reduction::colored_creature_spells_you_cast_cost_one_less::<{ cost_reduction::color(Color::Black) }>],
    abilities: &[triggered(CREATURE_SPELL_YOU_CAST, effects::each_opponent_loses_1_life_you_gain_1, "Whenever you cast a creature spell, each opponent loses 1 life and you gain 1 life.")],
    ..oracle::BONTUS_MONUMENT
};

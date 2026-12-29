use cantrip_api::*;
use cantrip_mechanics::triggers::YOUR_END_STEP;
use cantrip_mechanics::{effects, history};
use cantrip_oracle as oracle;

/// "At the beginning of your end step, if a creature died this turn, put a +1/+1 counter on this creature." An intervening "if"
/// (CR 603.4): a creature must have died this turn when the step begins and again as the ability resolves.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        YOUR_END_STEP,
        effects::plus_one_counter_on_this,
        "At the beginning of your end step, if a creature died this turn, put a +1/+1 counter on this creature.",
    )
    .condition(history::a_creature_died_this_turn)],
    ..oracle::BULETTE
};

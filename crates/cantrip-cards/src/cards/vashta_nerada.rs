use cantrip_api::*;
use cantrip_mechanics::{effects, history, triggers};
use cantrip_oracle as oracle;

/// "Morbid — At the beginning of each end step, if a creature died this turn, put a +1/+1 counter on this creature." (CR 207.2c,
/// 603.4, 122.1a): the intervening "if" is checked when the end step begins and again as the trigger resolves; any creature that
/// died this turn counts, this creature included (CR 700.4). Shadow and indestructible come from the printed card.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::EACH_END_STEP,
        effects::plus_one_counter_on_this,
        "Morbid \u{2014} At the beginning of each end step, if a creature died this turn, put a +1/+1 counter on this creature.",
    )
    .condition(history::a_creature_died_this_turn)],
    ..oracle::VASHTA_NERADA
};

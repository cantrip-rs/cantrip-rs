use cantrip_api::*;
use cantrip_mechanics::triggers::YOUR_END_STEP;
use cantrip_mechanics::{effects, history};
use cantrip_oracle as oracle;

/// "Revolt — At the beginning of your end step, if a permanent left the battlefield under your control this turn, put a +1/+1
/// counter on this creature." (CR 207.2c, 603.4): the shared revolt condition, asked at the step and again as it resolves.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        YOUR_END_STEP,
        effects::plus_one_counter_on_this,
        "Revolt — At the beginning of your end step, if a permanent left the battlefield under your control this turn, put a +1/+1 counter on this creature.",
    )
    .condition(history::disappear)],
    ..oracle::SOLEMN_RECRUIT
};

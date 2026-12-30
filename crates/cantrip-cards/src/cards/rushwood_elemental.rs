use cantrip_api::*;
use cantrip_mechanics::{effects, triggers::YOUR_UPKEEP};
use cantrip_oracle as oracle;

/// "At the beginning of your upkeep, you may put a +1/+1 counter on this creature." (CR 603.5, 122.1): the choice is asked as the
/// ability resolves; a "may" that is declined puts nothing.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        YOUR_UPKEEP,
        effects::may_put_a_counter_on_this::<{ CounterKind::PlusOne as usize }>,
        "At the beginning of your upkeep, you may put a +1/+1 counter on this creature.",
    )],
    ..oracle::RUSHWOOD_ELEMENTAL
};

use cantrip_api::*;
use cantrip_mechanics::{effects, history, triggers::EACH_END_STEP};
use cantrip_oracle as oracle;

/// "At the beginning of each end step, put X +1/+1 counters on each creature you control, where X is the number of creatures that
/// died under your control this turn" (CR 122.1, 608.2h, 700.4): X is counted as the ability resolves, and the counters go on every
/// creature its controller controls then, all at once.
fn counters_on_each_creature(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let x = history::creatures_died_this_turn(g, Some(item.controller)) as i32;
    effects::counters_on_creatures_you_control(g, item.controller, CounterKind::PlusOne, x);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        EACH_END_STEP,
        counters_on_each_creature,
        "At the beginning of each end step, put X +1/+1 counters on each creature you control, where X is the number of creatures that died under your control this turn.",
    )],
    ..oracle::PRIEST_OF_THE_CROSSING
};

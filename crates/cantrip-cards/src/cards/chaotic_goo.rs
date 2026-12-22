use cantrip_api::*;
use cantrip_mechanics::{effects, triggers::YOUR_UPKEEP};
use cantrip_oracle as oracle;

const ASK: Question = Question::new(
    "Flip",
    "flip a coin?",
    "If you win the flip, put a +1/+1 counter on this creature. If you lose the flip, remove a +1/+1 counter from it.",
    "Flip",
    "Don't flip",
);

/// "At the beginning of your upkeep, you may flip a coin. If you win the flip, put a +1/+1 counter on this creature. If you lose
/// the flip, remove a +1/+1 counter from this creature." (CR 503.1, 705.1, 122.1). Declining makes no flip; a creature with no
/// counters left has none to remove.
fn flip_for_a_counter(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    if !effects::ask_may(g, you, item.object, Purpose::Ask(&ASK))? {
        return Ok(());
    }
    let won = g.flip_coin(you);
    g.end_sentence();
    if won {
        g.add_counters(item.object, CounterKind::PlusOne, 1);
    } else {
        g.remove_counters(item.object, CounterKind::PlusOne, 1);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    // "This creature enters with three +1/+1 counters on it" (CR 614.1c), however it enters.
    enters: Some(effects::enters_with_counters::<{ CounterKind::PlusOne as usize }, 3>),
    abilities: &[triggered(
        YOUR_UPKEEP,
        flip_for_a_counter,
        "At the beginning of your upkeep, you may flip a coin. If you win the flip, put a +1/+1 counter on this creature. If you lose the flip, remove a +1/+1 counter from this creature.",
    )],
    ..oracle::CHAOTIC_GOO
};

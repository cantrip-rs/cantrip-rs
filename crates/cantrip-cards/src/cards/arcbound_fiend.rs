use cantrip_api::*;
use cantrip_mechanics::{effects, modular, targets, triggers};
use cantrip_oracle as oracle;

const MOVE: Question = Question::new(
    "MoveFromTarget",
    "move a +1/+1 counter from the target creature onto this creature?",
    "The counter comes off the target and goes on this creature",
    "Move the counter",
    "Don't",
);

/// "You may move a +1/+1 counter from target creature onto this creature" (CR 122.5, 608.2d): asked as the ability resolves.
/// With this creature gone, or no +1/+1 counter on the target, no counter could move, so nothing is asked.
fn may_move_a_counter_from_the_target(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    if !is_live(g, item.object) || g.obj(creature).counters(CounterKind::PlusOne) <= 0 {
        return Ok(());
    }
    if effects::ask_may(g, item.controller, item.object, Purpose::Ask(&MOVE))? {
        g.move_counters(creature, item.object, CounterKind::PlusOne, 1);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    enters: Some(modular::enters::<3>),
    abilities: &[
        triggered(
            triggers::YOUR_UPKEEP,
            may_move_a_counter_from_the_target,
            "At the beginning of your upkeep, you may move a +1/+1 counter from target creature onto this creature.",
        )
        .targets(&[targets::CREATURE]),
        modular::TRIGGER,
    ],
    ..oracle::ARCBOUND_FIEND
};

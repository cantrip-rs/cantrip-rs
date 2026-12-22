use cantrip_api::*;
use cantrip_mechanics::{effects, history, targets, triggers};
use cantrip_oracle as oracle;

/// "Creatures that entered this turn" (CR 115.1d, 400.7): a creature now, under any player's control, whose object entered the
/// battlefield this turn, a creature then or not. One that left and came back is the object that came back.
fn creature_that_entered_this_turn(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    (targets::CREATURE.filter)(q, asker, t) && matches!(t, Target::Object(id) if history::entered_this_turn(q.history(), id))
}

/// "Put three +1/+1 counters on each of any number of target creatures that entered this turn" (CR 122.1): each target still legal
/// as this resolves (CR 608.2b) gets three.
fn three_counters_on_each_target(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let creatures = targets::legal_objects(g, item);
    effects::counters_on_each(g, &creatures, CounterKind::PlusOne, 3);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggers::CASCADE,
        triggered(
            triggers::THIS_ENTERS,
            three_counters_on_each_target,
            "When this creature enters, put three +1/+1 counters on each of any number of target creatures that entered this turn.",
        )
        .targets(&[up_to(TargetSpec::ANY_NUMBER, creature_that_entered_this_turn)]),
    ],
    ..oracle::SWEET_GUM_RECLUSE
};

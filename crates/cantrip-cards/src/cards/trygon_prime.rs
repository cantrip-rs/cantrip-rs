use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers::THIS_ATTACKS};
use cantrip_oracle as oracle;

/// "Put a +1/+1 counter on it and a +1/+1 counter on up to one other target attacking creature. That creature can't be blocked
/// this turn." (CR 122.1, 115.1d): the counter on the target and the unblockability go only to a target still legal as the
/// ability resolves; "that creature" is that other target, never Trygon Prime itself (2022-10-07 ruling).
fn counter_on_this_and_on_other_target_unblockable(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let mut puts = vec![(item.object, CounterKind::PlusOne, 1)];
    puts.extend(targets::object(g, item, 0).map(|other| (other, CounterKind::PlusOne, 1)));
    g.add_counters_together(&puts);
    g.end_sentence();
    effects::target_creature_cant_be_blocked_this_turn(g, item)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ATTACKS,
        counter_on_this_and_on_other_target_unblockable,
        "Subterranean Assault — Whenever this creature attacks, put a +1/+1 counter on it and a +1/+1 counter on up to one other target attacking creature. That creature can't be blocked this turn.",
    )
    .targets(&[targets::ANOTHER_ATTACKING_CREATURE.optional()])],
    ..oracle::TRYGON_PRIME
};

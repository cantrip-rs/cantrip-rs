use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers::{THIS_ENTERS, YOU_ATTACK}};
use cantrip_oracle as oracle;

/// An attacking creature with a +1/+1 counter on it (CR 508.1, 122.1): the target filter for Urdnan's attack trigger.
fn attacking_creature_with_plus_one_counter(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    targets::attacking_creature_filter(q, asker, t) && matches!(t, Target::Object(id) if q.obj(id).counters(CounterKind::PlusOne) > 0)
}

/// "Target attacking creature with a +1/+1 counter on it gains first strike until end of turn. If that creature has two or more
/// +1/+1 counters on it, it gains double strike until end of turn instead": the count is read as the ability resolves.
fn first_strike_or_double_strike(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    if g.obj(creature).counters(CounterKind::PlusOne) >= 2 {
        effects::gain_until_end_of_turn(g, item.object, creature, Keyword::DoubleStrike);
    } else {
        effects::gain_until_end_of_turn(g, item.object, creature, Keyword::FirstStrike);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(THIS_ENTERS, effects::plus_one_counter_on_target, "When Urdnan enters, put a +1/+1 counter on target creature.")
            .targets(&[targets::CREATURE]),
        triggered(
            YOU_ATTACK,
            first_strike_or_double_strike,
            "Whenever you attack, target attacking creature with a +1/+1 counter on it gains first strike until end of turn. If that creature has two or more +1/+1 counters on it, it gains double strike until end of turn instead.",
        )
        .targets(&[target(attacking_creature_with_plus_one_counter)]),
    ],
    ..oracle::URDNAN_DROMOKA_WARRIOR
};

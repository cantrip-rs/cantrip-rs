use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "Remove a +1/+1 counter from target creature an opponent controls" (CR 122.1, 608.2b): one counter of that kind, or nothing if the
/// creature has none.
fn remove_a_plus_one_counter_from_target(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    g.remove_counters(creature, CounterKind::PlusOne, 1);
    Ok(())
}

/// Heroic: "Whenever you cast a spell that targets this creature, put a +1/+1 counter on it." Then "Whenever a +1/+1 counter is put on
/// this creature, remove a +1/+1 counter from target creature an opponent controls." The second triggers once for each
/// counter put on, whatever put it there (CR 603.2, 601.2c, 122.1).
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::YOU_CAST_A_SPELL_THAT_TARGETS_THIS,
            effects::plus_one_counter_on_this,
            "Heroic \u{2014} Whenever you cast a spell that targets this creature, put a +1/+1 counter on it.",
        ),
        triggered(
            triggers::PLUS_ONE_COUNTER_PUT_ON_THIS,
            remove_a_plus_one_counter_from_target,
            "Whenever a +1/+1 counter is put on this creature, remove a +1/+1 counter from target creature an opponent controls.",
        )
        .targets(&[targets::CREATURE_AN_OPPONENT_CONTROLS]),
    ],
    ..oracle::BLOODCRAZED_HOPLITE
};

use cantrip_api::*;
use cantrip_api::pay::PayRule;
use cantrip_mechanics::{counters, effects, triggers};
use cantrip_oracle as oracle;

/// "Remove all +1/+1 counters from this creature" (CR 118.3): however many there are, a multiple of five or not (the 2014-04-26 ruling).
static REMOVE_ALL_PLUS_ONE_COUNTERS: PayRule = counters::remove_all_from_this::<{ CounterKind::PlusOne as usize }>(|_, _| "Remove all +1/+1 counters".into());

/// "For each five counters removed this way, take an extra turn after this one" (CR 500.7, 107.1a): twelve removed are two turns, four none.
fn an_extra_turn_for_each_five_removed(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.add_extra_turns(item.controller, item.counted as u32 / 5);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::YOU_CAST_A_SPELL_THAT_TARGETS_THIS,
            effects::plus_one_counter_on_this,
            "Heroic \u{2014} Whenever you cast a spell that targets this creature, put a +1/+1 counter on it.",
        ),
        ability(
            part(&REMOVE_ALL_PLUS_ONE_COUNTERS, 1),
            an_extra_turn_for_each_five_removed,
            "Remove all +1/+1 counters from this creature: For each five counters removed this way, take an extra turn after this one.",
        )
        .counted_by(counters::on_this::<{ CounterKind::PlusOne as usize }>),
    ],
    ..oracle::SAGE_OF_HOURS
};

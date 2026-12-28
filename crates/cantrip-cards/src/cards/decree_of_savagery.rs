use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

const ASK: Question = Question::new("FourCountersOnTarget", "put four +1/+1 counters on target creature?", "", "Put them", "Don't");

/// "Put four +1/+1 counters on each creature you control" (CR 122.1): the creatures its controller controls as it resolves.
fn four_counters_on_each_creature_you_control(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::counters_on_creatures_you_control(g, item.controller, CounterKind::PlusOne, 4);
    Ok(())
}

/// "When you cycle this card, you may put four +1/+1 counters on target creature" (CR 603.5): asked as it resolves.
fn may_put_four_counters_on_target(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if !effects::ask_may(g, item.controller, item.object, Purpose::Ask(&ASK))? {
        return Ok(());
    }
    effects::plus_one_counters_on_target::<4>(g, item)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], four_counters_on_each_creature_you_control),
    abilities: &[
        triggers::cycling(mana("{4}{G}{G}"), "Cycling {4}{G}{G} ({4}{G}{G}, Discard this card: Draw a card.)"),
        triggered(
            triggers::YOU_CYCLE_THIS_CARD,
            may_put_four_counters_on_target,
            "When you cycle this card, you may put four +1/+1 counters on target creature.",
        )
        .targets(&[targets::CREATURE]),
    ],
    ..oracle::DECREE_OF_SAVAGERY
};

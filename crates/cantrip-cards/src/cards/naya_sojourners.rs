use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

const ASK: Question = Question::new("PlusOneCounterTarget", "put a +1/+1 counter on target creature?", "", "Put it", "Don't");

/// "You may put a +1/+1 counter on target creature" (CR 603.5): asked as the trigger resolves; declining puts none.
fn may_put_a_counter_on_target(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if !effects::ask_may(g, item.controller, item.object, Purpose::Ask(&ASK))? {
        return Ok(());
    }
    effects::plus_one_counters_on_target::<1>(g, item)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggers::cycling(mana("{2}{G}"), "Cycling {2}{G} ({2}{G}, Discard this card: Draw a card.)"),
        triggered(
            triggers::YOU_CYCLE_THIS_CARD,
            may_put_a_counter_on_target,
            "When you cycle this card, you may put a +1/+1 counter on target creature.",
        )
        .targets(&[targets::CREATURE]),
        triggered(triggers::THIS_DIES, may_put_a_counter_on_target, "When this creature dies, you may put a +1/+1 counter on target creature.")
            .targets(&[targets::CREATURE]),
    ],
    ..oracle::NAYA_SOJOURNERS
};

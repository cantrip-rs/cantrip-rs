use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "Whenever this creature attacks, remove a -1/-1 counter from it. If you do, you gain 1 life." (CR 122.1, 119.3). The life is
/// gained only if a counter was actually removed (CR 608.2c), which `remove_counters` says.
fn remove_a_minus_one_counter_then_gain_1_life_if_you_do(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if g.remove_counters(item.object, CounterKind::MinusOne, 1) > 0 {
        g.gain_life(item.controller, 1);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::THIS_ENTERS, effects::minus_one_counters_on_target::<3>, "When this creature enters, put three -1/-1 counters on target creature you control.")
            .targets(&[targets::CREATURE_YOU_CONTROL]),
        triggered(triggers::THIS_ATTACKS, remove_a_minus_one_counter_then_gain_1_life_if_you_do, "Whenever this creature attacks, remove a -1/-1 counter from it. If you do, you gain 1 life."),
    ],
    ..oracle::EXEMPLAR_OF_STRENGTH
};

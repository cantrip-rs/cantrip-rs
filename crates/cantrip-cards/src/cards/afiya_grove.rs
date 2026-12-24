use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "When this enchantment has no +1/+1 counters on it, sacrifice it" (CR 603.8): a state trigger, true as soon as this has none,
/// read from the game state as the trigger is checked (the counter it lost is already gone).
fn no_plus_one_counters_on_this(q: &dyn Query, asker: &Asker) -> bool {
    q.state().obj(asker.source).counters(CounterKind::PlusOne) == 0
}

pub static CARD: CardDef = CardDef {
    enters: Some(effects::enters_with_plus_one_counters::<3>),
    abilities: &[
        triggered(
            triggers::YOUR_UPKEEP,
            effects::move_a_plus_one_counter_from_this_onto_target,
            "At the beginning of your upkeep, move a +1/+1 counter from this enchantment onto target creature.",
        )
        .targets(&[targets::CREATURE]),
        state_triggered(
            no_plus_one_counters_on_this,
            effects::sacrifice_self,
            "When this enchantment has no +1/+1 counters on it, sacrifice it.",
        ),
    ],
    ..oracle::AFIYA_GROVE
};

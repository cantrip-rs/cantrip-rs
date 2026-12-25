use cantrip_api::*;
use cantrip_mechanics::{effects, triggers::THIS_BLOCKS};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(THIS_BLOCKS, effects::plus_one_counter_on_this, "Whenever this creature blocks, put a +1/+1 counter on it."),
        ability(
            remove_counters(CounterKind::PlusOne, 1),
            effects::this_cant_be_blocked_this_turn,
            "Remove a +1/+1 counter from this creature: This creature can't be blocked this turn.",
        ),
    ],
    ..oracle::SPINCRUSHER
};

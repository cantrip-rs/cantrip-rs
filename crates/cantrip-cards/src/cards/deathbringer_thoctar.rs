use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when(EventMask::ZONE_CHANGE, triggers::another_creature_dies),
            effects::may_put_a_counter_on_this::<{ CounterKind::PlusOne as usize }>,
            "Whenever another creature dies, you may put a +1/+1 counter on this creature.",
        ),
        ability(remove_counters(CounterKind::PlusOne, 1), effects::damage_first_target::<1>, "Remove a +1/+1 counter from this creature: It deals 1 damage to any target.")
            .targets(&[targets::ANY]),
    ],
    ..oracle::DEATHBRINGER_THOCTAR
};

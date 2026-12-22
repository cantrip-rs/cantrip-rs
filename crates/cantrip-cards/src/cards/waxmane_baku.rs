use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::SPIRIT_OR_ARCANE_SPELL_YOU_CAST,
            effects::may_put_a_counter_on_this::<{ CounterKind::Ki as usize }>,
            "Whenever you cast a Spirit or Arcane spell, you may put a ki counter on this creature.",
        ),
        ability(
            cost("{1}").and(remove_any_number_of_counters(CounterKind::Ki)),
            effects::tap_targets,
            "{1}, Remove X ki counters from this creature: Tap X target creatures.",
        )
        .targets(&[targets::CREATURE.counted()]),
    ],
    ..oracle::WAXMANE_BAKU
};

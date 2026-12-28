use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// Haste is a core keyword. "Whenever you cast a noncreature spell, put an oil counter on this creature" (CR 603.2, 122.1),
/// then "{T}, Remove an oil counter from this creature: It deals 1 damage to each opponent" (CR 602.2): the counter is a cost.
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::NONCREATURE_SPELL_YOU_CAST,
            effects::counters_on_self::<{ CounterKind::Oil as usize }, 1>,
            "Whenever you cast a noncreature spell, put an oil counter on this creature.",
        ),
        ability(
            TAP.and(remove_counters(CounterKind::Oil, 1)),
            effects::damage_each_opponent_n::<1>,
            "{T}, Remove an oil counter from this creature: It deals 1 damage to each opponent.",
        ),
    ],
    ..oracle::SAWBLADE_SCAMP
};

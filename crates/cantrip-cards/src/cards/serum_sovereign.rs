use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "Whenever you cast a noncreature spell, put an oil counter on this creature" (CR 603.1, 122.1),
/// then "{U}, Remove an oil counter from this creature: Draw a card, then scry 2" (CR 602.2): the counter is a cost.
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when_asked(EventMask::SPELL_CAST, triggers::noncreature_spell_you_cast),
            effects::counters_on_self::<{ CounterKind::Oil as usize }, 1>,
            "Whenever you cast a noncreature spell, put an oil counter on this creature.",
        ),
        ability(
            cost("{U}").and(remove_counters(CounterKind::Oil, 1)),
            effects::draw_a_card_then_scry::<2>,
            "{U}, Remove an oil counter from this creature: Draw a card, then scry 2.",
        ),
    ],
    ..oracle::SERUM_SOVEREIGN
};

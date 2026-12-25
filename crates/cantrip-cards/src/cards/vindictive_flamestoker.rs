use cantrip_api::*;
use cantrip_mechanics::{cost_reduction, effects, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when_asked(EventMask::SPELL_CAST, triggers::noncreature_spell_you_cast),
            effects::counters_on_self::<{ CounterKind::Oil as usize }, 1>,
            "Whenever you cast a noncreature spell, put an oil counter on this creature.",
        ),
        ability(
            cost("{6}{R}").and(SACRIFICE_THIS),
            |g, item| effects::discard_hand_then_draw(g, item, 4),
            "{6}{R}, Sacrifice this creature: Discard your hand, then draw four cards. This ability costs {1} less to activate for each oil counter on this creature.",
        )
        .cost_change(cost_reduction::ability_cheaper_per_counter_on_this::<{ CounterKind::Oil as usize }>),
    ],
    ..oracle::VINDICTIVE_FLAMESTOKER
};

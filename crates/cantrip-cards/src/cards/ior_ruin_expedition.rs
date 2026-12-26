use cantrip_api::*;
use cantrip_mechanics::{effects, triggers::LANDFALL};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            LANDFALL,
            effects::may_put_a_counter_on_this::<{ CounterKind::Quest as usize }>,
            "Landfall \u{2014} Whenever a land you control enters, you may put a quest counter on this enchantment.",
        ),
        ability(
            remove_counters(CounterKind::Quest, 3).and(SACRIFICE_THIS),
            |g, item| effects::draw(g, item, 2),
            "Remove three quest counters from this enchantment and sacrifice it: Draw two cards.",
        ),
    ],
    ..oracle::IOR_RUIN_EXPEDITION
};

use cantrip_api::*;
use cantrip_mechanics::{effects, library, triggers::LANDFALL};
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
            library::search_for_two_basic_lands_onto_the_battlefield_tapped,
            "Remove three quest counters from this enchantment and sacrifice it: Search your library for up to two basic land cards, put them onto the battlefield tapped, then shuffle.",
        ),
    ],
    ..oracle::KHALNI_HEART_EXPEDITION
};

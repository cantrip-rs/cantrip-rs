use cantrip_api::*;
use cantrip_mechanics::library;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(
            cost("{2}{G}").and(TAP).and(put_counters(CounterKind::Verse, 1)),
            library::search_for_a_creature_of_its_counters_to_battlefield::<{ CounterKind::Verse as usize }>,
            "{2}{G}, {T}, Put a verse counter on Yisan: Search your library for a creature card with mana value equal to the number of verse counters on Yisan, put it onto the battlefield, then shuffle.",
        ),
    ],
    ..oracle::YISAN_THE_WANDERER_BARD
};

use cantrip_api::*;
use cantrip_mechanics::{effects, shuffle_hands_and_graveyards_in_and_draw_seven, triggers};
use cantrip_oracle as oracle;

/// "Shuffle your hand and graveyard into your library, then draw seven cards. Exile this artifact." (CR 701.24, 121.1,
/// 608.2c): whatever has become of the Clock, the shuffle and the draw happen; the Clock is exiled only if it is still the
/// permanent it was (its ruling; CR 400.7).
fn midnight(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    shuffle_hands_and_graveyards_in_and_draw_seven(g, &[item.controller]);
    g.end_sentence();
    g.exile_all(&[item.object]);
    Ok(())
}

/// "{T}: Add {U}." (CR 605.1a), "{2}{U}: Put an hour counter on this artifact.", "At the beginning of each upkeep, put an hour
/// counter on this artifact." and "When the twelfth hour counter is put on this artifact, ..." (CR 603.2c, 122.6): once, as
/// the count first reaches twelve or more, by any route (its ruling).
pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add(Mana::U), "{T}: Add {U}."),
        ability(
            cost("{2}{U}"),
            effects::counters_on_self::<{ CounterKind::Hour as usize }, 1>,
            "{2}{U}: Put an hour counter on this artifact.",
        ),
        triggered(
            triggers::EACH_UPKEEP,
            effects::counters_on_self::<{ CounterKind::Hour as usize }, 1>,
            "At the beginning of each upkeep, put an hour counter on this artifact.",
        ),
        triggered(
            when_asked(EventMask::COUNTERS, triggers::nth_counter_put_on_this::<{ CounterKind::Hour as u8 }, 12>),
            midnight,
            "When the twelfth hour counter is put on this artifact, shuffle your hand and graveyard into your library, then draw seven cards. Exile this artifact.",
        ),
    ],
    ..oracle::MIDNIGHT_CLOCK
};

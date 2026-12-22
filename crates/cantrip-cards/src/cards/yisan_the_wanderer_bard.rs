use cantrip_api::*;
use cantrip_mechanics::{library, select};
use cantrip_oracle as oracle;

/// "Search your library for a creature card with mana value equal to the number of verse counters on Yisan, put it onto the
/// battlefield, then shuffle" (CR 701.23, 202.3): the counter put on as a cost is among them, and a Yisan that has left counts as
/// it last existed (its ruling; CR 608.2h).
fn next_verse(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let verses = g.obj(item.object).counters(CounterKind::Verse) as u32;
    let rule = select::creature_cards(select::up_to(1)).with(select::mana_value_exactly(verses));
    library::find_to_battlefield(g, item.controller, item.object, rule, false)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(
            cost("{2}{G}").and(TAP).and(put_counters(CounterKind::Verse, 1)),
            next_verse,
            "{2}{G}, {T}, Put a verse counter on Yisan: Search your library for a creature card with mana value equal to the number of verse counters on Yisan, put it onto the battlefield, then shuffle.",
        ),
    ],
    ..oracle::YISAN_THE_WANDERER_BARD
};

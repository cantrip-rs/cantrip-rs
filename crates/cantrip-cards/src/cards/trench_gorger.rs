use cantrip_api::*;
use cantrip_mechanics::{library, select, targets, triggers};
use cantrip_oracle as oracle;

const ASK: Question =
    Question::new("SearchLibrary", "search your library for any number of land cards?", "Exile them, then shuffle", "Search", "Don't search");

/// "You may search your library for any number of land cards, exile them, then shuffle. If you do, this creature has base power and base
/// toughness each equal to the number of cards exiled this way." (CR 701.23, 613.4b): the search may be made though it has left (the
/// ruling), and one that finds nothing still makes it 0/0. The number doesn't change later, and it lasts (CR 611.2a).
fn dig(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    if !library::ask_may_search(g, you, item.object, &ASK)? {
        return Ok(());
    }
    let found = library::search(g, you, you, item.object, SearchDestination::Exile, select::land_cards(select::ANY_NUMBER))?;
    let exiled = g.exile_all(&found).into_iter().filter(|&card| g.obj(card).zone.is(ZoneKind::Exile)).count() as i32;
    g.shuffle(you);
    g.end_sentence();
    if targets::permanent(g, item.object) {
        g.add_effect(item.object, item.object, EffectKind::SetPt(exiled, exiled), Duration::Indefinite);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        dig,
        "When this creature enters, you may search your library for any number of land cards, exile them, then shuffle. If you do, this creature has base power and base toughness each equal to the number of cards exiled this way.",
    )],
    ..oracle::TRENCH_GORGER
};

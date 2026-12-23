use cantrip_api::*;
use cantrip_mechanics::{library, select};
use cantrip_oracle as oracle;

/// "Search your library for a card, put it into your graveyard, then shuffle" (CR 701.23): no quality is stated, so a card is found if there
/// is one (CR 701.23b). "If it's an instant or sorcery card, put a +1/+1 counter on this creature": read of the card where it now is.
fn search_to_graveyard(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let found = library::find_to_graveyard(g, item.controller, item.object, select::CARD)?;
    if found.iter().any(|&card| library::instant_or_sorcery_card(g, card)) {
        g.add_counters(item.object, CounterKind::PlusOne, 1);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(TAP, search_to_graveyard, "{T}: Search your library for a card, put it into your graveyard, then shuffle. If it's an instant or sorcery card, put a +1/+1 counter on this creature.")],
    ..oracle::ORIQ_LOREMAGE
};

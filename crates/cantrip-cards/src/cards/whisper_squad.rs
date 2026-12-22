use cantrip_api::*;
use cantrip_mechanics::library;
use cantrip_mechanics::select;
use cantrip_oracle as oracle;

/// "Search your library for a card named Whisper Squad, put it onto the battlefield tapped, then shuffle" (CR 701.23): the
/// card may go unfound (CR 701.23b); the library is shuffled either way.
fn fetch(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let rule = select::cards(select::up_to(1)).with(select::named(g.card_id(&CARD)));
    library::find_to_battlefield(g, item.controller, item.object, rule, true)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(cost("{1}{B}"), fetch, "{1}{B}: Search your library for a card named Whisper Squad, put it onto the battlefield tapped, then shuffle."),
    ],
    ..oracle::WHISPER_SQUAD
};

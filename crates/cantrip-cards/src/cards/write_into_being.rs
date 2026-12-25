use cantrip_api::*;
use cantrip_mechanics::{choose, library, manifest, select, top_of_library};
use cantrip_oracle as oracle;

/// "Look at the top two cards of your library. Manifest one of those cards, then put the other on the top or bottom of your library"
/// (CR 701.20e, 701.40a, 608.2c): the other players see neither card. The only card of a library is manifested, and nothing is put
/// back; a card kept from entering (CR 701.40f) stays in the library.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let looked = top_of_library(g, you, 2);
    g.look_at(you, &looked);
    g.end_sentence();
    let chosen = choose::select(g, you, item.object, Purpose::Choose, looked.clone(), select::cards(select::exactly(1)))?;
    manifest::manifest_cards(g, you, &chosen)?;
    g.end_sentence();
    for other in looked.into_iter().filter(|card| !chosen.contains(card)) {
        library::owner_puts_on_top_or_bottom(g, item.object, other)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], effect), ..oracle::WRITE_INTO_BEING };

use cantrip_api::*;
use cantrip_mechanics::{clash, library};
use cantrip_oracle as oracle;

/// "Reveal cards from the top of your library until you reveal a land card. Put that card onto the battlefield and the rest on the
/// bottom of your library in any order." (CR 701.20, 401.4), then the clash with the card now on top. A library with no land is
/// revealed whole and put back in the order chosen.
fn land_and_clash(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let (land, rest) = library::reveal_until(g, you, &|q, card| q.chars(card).is(CardType::Land));
    if let Some(land) = land {
        g.put_onto_battlefield(land, you, false)?;
    }
    let bottom = library::ask_library_order(g, you, item.object, &rest, DestinationKind::LibraryBottom)?;
    g.arrange_library(you, &[], &bottom);
    clash::return_this_spell_if_you_win(g, item)
}

pub static CARD: CardDef = CardDef { spell: spell(&[], land_and_clash), ..oracle::RECROSS_THE_PATHS };

use cantrip_api::*;
use cantrip_mechanics::{library, select, threshold};
use cantrip_oracle as oracle;

/// "Search your library for a basic land card, put that card onto the battlefield tapped, then shuffle. Threshold — If there are
/// seven or more cards in your graveyard, instead search your library for up to three basic land cards, put them onto the
/// battlefield tapped, then shuffle." (CR 701.23, 701.24, 608.2c): the threshold is read as the spell resolves, so the spell
/// itself is not in the graveyard yet. Without it one basic land is searched for, exactly (the card says "a", not "up to");
/// with it, up to three, and fewer or none may be found (CR 701.23b).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let rule = if threshold(g, you) { select::basic_land_cards(select::up_to(3)) } else { select::basic_land_cards(select::exactly(1)) };
    library::find_to_battlefield(g, you, item.object, rule, true)?;
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], effect), ..oracle::FAR_WANDERINGS };

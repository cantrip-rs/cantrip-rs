use cantrip_api::*;
use cantrip_mechanics::library;
use cantrip_oracle as oracle;

/// "Reveal cards from the top of your library until you reveal three nonland cards. Put the nonland cards revealed this way into
/// your hand, then put the rest of the revealed cards on the bottom of your library in any order" (CR 701.20, 401.4). With fewer
/// than three nonland cards left, the whole library is revealed and its nonland cards go to hand.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let player = item.controller;
    let (found, rest) = library::reveal_until_n(g, player, 3, &|q, card| !q.chars(card).is(CardType::Land));
    g.return_to_hand_revealed(&found);
    let bottom = library::ask_library_order(g, player, item.object, &rest, DestinationKind::LibraryBottom)?;
    g.arrange_library(player, &[], &bottom);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], effect),
    ..oracle::FATHOM_TRAWL
};

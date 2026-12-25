use cantrip_api::*;
use cantrip_mechanics::{cards_in_hand, choose, library, select};
use cantrip_oracle as oracle;

/// "Reveal a card from your hand. Search your library for a card with the same name as that card, reveal it, put it into your
/// hand, then shuffle. Hellbent — If you have no cards in hand, instead search your library for a card, put it into your hand,
/// then shuffle" (CR 701.23, 608.2c). The hand is read as the spell resolves, the spell itself already gone from it: with no card
/// in hand there is nothing to reveal, so the hellbent search is the only one. The named search is for up to one card (CR 701.23b).
fn infernal_tutor(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    if cards_in_hand(g, you) == 0 {
        return library::search_for_a_card_to_hand(g, item);
    }
    let hand = g.hand_of(you).to_vec();
    let revealed = choose::select(g, you, item.object, Purpose::Reveal, hand, select::cards(select::exactly(1)))?;
    let Some(&card) = revealed.first() else { return Ok(()) };
    g.reveal(you, &[card]);
    g.end_sentence();
    let name = g.chars(card).card;
    library::find_to_hand(g, you, item.object, select::cards(select::up_to(1)).with(select::named(name)), true)?;
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], infernal_tutor), ..oracle::INFERNAL_TUTOR };

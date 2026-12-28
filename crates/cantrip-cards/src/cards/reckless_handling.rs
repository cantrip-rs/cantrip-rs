use cantrip_api::*;
use cantrip_mechanics::{cards_at_random_from_hand, effects, hand, library, select};
use cantrip_oracle as oracle;

/// "Search your library for an artifact card, reveal it, put it into your hand, shuffle, then discard a card at random. If an
/// artifact card was discarded this way, Reckless Handling deals 2 damage to each opponent." (CR 701.23, 701.9b). The card
/// found may be the one discarded. The discarded card is read where the discard put it, whether that was the
/// graveyard or, by a replacement, elsewhere (CR 701.9c).
fn search_then_discard_then_damage(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    library::find_to_hand(g, item.controller, item.object, select::ARTIFACT_CARD, true)?;
    let picked = cards_at_random_from_hand(g, item.controller, 1);
    let discarded = g.discard_at_random(&picked, false).first().and_then(|&card| hand::discarded_chars(&*g, card));
    if discarded.is_some_and(|card| card.is(CardType::Artifact)) {
        effects::damage_each_opponent_n::<2>(g, item)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], search_then_discard_then_damage),
    ..oracle::RECKLESS_HANDLING
};

//! Parley (CR 701.20 reveal, 121.2c draw), printed in two forms. "Each player reveals the top card of their library, then draws a
//! card" is `parley`: Ambassador K'Ehleyr and Alexander, Ship's Fool. "Each player reveals the top card of their library. For each
//! nonland card revealed this way, [effect]. Then each player draws a card" is `reveal_top_cards` or `reveal_counting_nonland`,
//! the card's own effect, and `effects::each_player_draws_a_card`, so the effect is done before anyone draws (CR 608.2c).
//!
//! The reveal comes first and is seen by every player; the draws are the active player's first and then each other player's in
//! turn order (CR 121.2c), every player still in the game and none who has left (CR 800.4a). A player whose library is empty
//! attempts the draw and loses the game the next time state-based actions are checked (CR 121.4, 704.5b).

use crate::top_of_library;
use cantrip_api::*;

/// Parley: every player in the game reveals the top card of their library, then each draws a card, in APNAP order.
/// Returns the cards revealed, in that order, so the card can read them (K'Ehleyr counts the nonland cards among them;
/// each is still the same object once drawn, CR 400.7).
pub fn parley(g: &mut dyn Game) -> Vec<ObjectId> {
    let mut revealed = Vec::new();
    instruction(g, |g| {
        revealed = reveal_each_top_card(g);
        for p in g.state().apnap().collect::<Vec<_>>() {
            g.draw(p, 1);
        }
    });
    revealed
}

/// "Each player reveals the top card of their library" as a sentence of its own: the cards revealed, in turn order from the
/// active player, still on top of their libraries. Phabine, Boss's Confidant counts lands and nonland cards among them.
pub fn reveal_top_cards(g: &mut dyn Game) -> Vec<ObjectId> {
    let mut revealed = Vec::new();
    instruction(g, |g| revealed = reveal_each_top_card(g));
    revealed
}

/// `reveal_top_cards`, and the number of nonland cards revealed this way: a player with no library reveals none. Rousing of
/// Souls, Selvala's Charge, Selvala's Enforcer, Selvala, Explorer Returned, Cutthroat Negotiator, Storm Fleet Negotiator,
/// Woodvine Elemental and Innocuous Researcher print it.
pub fn reveal_counting_nonland(g: &mut dyn Game) -> u32 {
    let revealed = reveal_top_cards(g);
    count_u32(revealed.into_iter().filter(|&card| !g.chars(card).is(CardType::Land)).count())
}

fn reveal_each_top_card(g: &mut dyn Game) -> Vec<ObjectId> {
    let mut revealed = Vec::new();
    for p in g.state().apnap().collect::<Vec<_>>() {
        if let Some(&card) = top_of_library(g, p, 1).first() {
            g.reveal(p, &[card]);
            revealed.push(card);
        }
    }
    revealed
}

//! Amplify (CR 702.38a), a static ability: "As this object enters, reveal any number of cards from your hand that share a
//! creature type with it. This permanent enters with N +1/+1 counters on it for each card revealed this way. You can't reveal
//! this card or any other cards that are entering the battlefield at the same time as this card." It is a replacement effect
//! of the entry (CR 614.1c, 614.12), whatever the permanent enters from, so the cards are revealed before it is on the
//! battlefield, and nobody can respond.
//!
//! A card with amplify N has `enters: Some(amplify::enters::<N>)`. Its reminder text names the creature types it is printed
//! with, but the rule asks what it shares: the types are read off the permanent, never written on the card.

use crate::{choose, select, statics};
use cantrip_api::*;

/// Amplify `N`: the player the permanent enters under is shown their hand and chooses any number of the cards in it that share
/// a creature type with the permanent as it would exist on the battlefield (CR 614.12), none included, and reveals them (CR
/// 701.20a). The permanent itself and any other card entering with it are in `GameState::moving_together`, and are left out. A
/// changeling and a kindred card that is no creature have creature types too (CR 205.3m, 308.2, 702.73a). The player is asked
/// whenever they hold a card, one to reveal or not, so that the question tells nobody anything about the hand (CR 400.2).
/// Each instance of amplify works separately (CR 702.38b): it is called once for each, and may reveal the same cards again.
pub fn enters<const N: i32>(g: &mut dyn Game, entering: &mut Entering) -> Result<(), Suspend> {
    let you = entering.controller;
    let hand: Vec<ObjectId> = {
        let moving = g.state().moving_together.borrow();
        g.state().zone(Zone::hand(you)).iter().copied().filter(|card| !moving.contains(card)).collect()
    };
    if hand.is_empty() {
        return Ok(());
    }
    let types = g.chars_as_enters(entering).subtypes;
    let sharing = hand.iter().copied().filter(|&card| statics::shares_creature_type(types, g.chars(card).subtypes)).collect();
    let rule = select::Selection::listed(select::ANY_NUMBER, &hand, sharing);
    let revealed = choose::select(g, you, entering.object, Purpose::Reveal, hand, rule)?;
    g.reveal(you, &revealed);
    entering.counters[CounterKind::PlusOne as usize] += N * revealed.len() as i32;
    Ok(())
}

//! Kinship (CR 207.2c), Morningtide's ability word: "Kinship — At the beginning of your upkeep, you may look at the top card of
//! your library. If it shares a creature type with this creature, you may reveal it. If you do, [effect]." The word has no
//! rules meaning, so what is shared is the look and the reveal; the card stays on top of the library unless the effect moves it.
//!
//! A card's ability is `triggered(YOUR_UPKEEP, f, "Kinship \u{2014} At the beginning ...")`, and `f` goes on with
//! `if let Some(card) = kinship::revealed(g, item)? { .. }`: `card` is the one revealed, for an effect that reads it ("this
//! creature deals damage equal to that card's mana value") or moves it.

use crate::statics::shares_creature_type;
use crate::{effects, top_of_library};
use cantrip_api::*;

const LOOK: Question = Question::new("LookAtTopCard", "look at the top card of your library?", "", "Look", "Don't");
const REVEAL: Question = Question::new(
    "RevealKin",
    "reveal the card you looked at?",
    "Only a card that shares a creature type with this creature is",
    "Reveal it",
    "Don't",
);

/// "You may look at the top card of your library. If it shares a creature type with this creature, you may reveal it" (CR 701.20,
/// 205.3m): the card, if it was revealed. This creature's types are what they are now, or as it last was if it has left the battlefield (CR
/// 608.2h). Whoever looks is asked about the reveal whatever the card is, since asking only about one that shares a type would
/// tell the other players that it does (CR 400.2); a yes to one that doesn't reveals nothing. An empty library has nothing to
/// look at. Every kinship card prints it.
pub fn revealed(g: &mut dyn Game, item: &StackItem) -> Result<Option<ObjectId>, Suspend> {
    let you = item.controller;
    let Some(&top) = top_of_library(g, you, 1).first() else { return Ok(None) };
    if !effects::ask_may(g, you, item.object, Purpose::Ask(&LOOK))? {
        return Ok(None);
    }
    g.look_at(you, &[top]);
    let reveals = effects::ask_may(g, you, item.object, Purpose::Ask(&REVEAL))?;
    if !reveals || !shares_creature_type(g.chars(top).subtypes, g.chars(item.object).subtypes) {
        return Ok(None);
    }
    g.reveal(you, &[top]);
    Ok(Some(top))
}

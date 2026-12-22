//! Partner with [name] (CR 702.124j): "'Partner with [name]' represents two abilities." The one that matters in a game is a
//! triggered ability: "When this permanent enters, target player may search their library for a card named [name], reveal it,
//! put it into their hand, then shuffle." The other is about commanders and deck construction, which is checked where decks
//! are (`DeckRules`), not here. Alisaie Leveilleur, Chakram Slinger, Proud Mentor and Virtus the Veiled print it.
//!
//! A card with it lists `partner_with!(name, text)` among its `abilities`: `name` is the whole name of the partner, as its card
//! prints it, and `text` the keyword as this card prints it. The reminder text often shortens the name ("may put Bebop into
//! their hand") and many printings leave it out; the ability is the same.
//!
//! ```ignore
//! abilities: &[partner_with!("Blue, Loyal Raptor", "Partner with Blue, Loyal Raptor")],
//! ```
//!
//! The target player, an opponent as well as you, is the one who chooses to search, who searches their own library and who may
//! fail to find the card (CR 701.23b), so what stops a player searching is asked of them. The card is known by any of its names
//! (CR 201.2a, 201.4b: each half of a split card, each face's name of a card written "A // B"). The name is a rule's word, not
//! the card's: an effect that changes the text "Blue" or "Shark" changes no name (CR 612.2).

use crate::{library, targets, triggers};
use cantrip_api::*;

#[doc(hidden)]
pub use crate::select::{up_to, Part, Selection};
#[doc(hidden)]
pub use cantrip_api as api;

/// Whether each card chosen has the name `name` (CR 201.2a). Use `partner_with!`.
pub fn named(q: &dyn Query, choice: &Choice, name: &str) -> Verdict {
    Verdict::each(choice, |card| library::object_names(q, card).contains(&name))
}

/// The ability's resolution (CR 702.124j): the target player may search their library for `partner`, the search `ask` words,
/// reveal the card found, put it into their hand, then shuffle. Declined or forbidden, there is no search and no shuffle.
pub fn resolve(g: &mut dyn Game, item: &StackItem, ask: &'static Question, partner: Selection) -> Result<(), Suspend> {
    let Some(player) = item.target(0).player() else { return Ok(()) };
    if library::ask_may_search(g, player, item.object, ask)? {
        library::find_to_hand(g, player, item.object, partner, true)?;
    }
    Ok(())
}

/// The triggered ability of partner with [name], `effect` being the card's `resolve` with that name. Use `partner_with!`.
pub const fn ability(effect: Effect, text: &'static str) -> AbilityDef {
    triggered(triggers::THIS_ENTERS, effect, text).targets(&[targets::PLAYER])
}

/// Partner with [name] (CR 702.124j): `partner_with!(name, text)`; see the module.
#[macro_export]
macro_rules! partner_with {
    ($name:literal, $text:expr) => {{
        use $crate::partner_with::{api, up_to, Part, Selection};
        const ASK: api::Question = api::Question::new(
            "SearchLibrary",
            concat!("search your library for a card named ", $name, "?"),
            "Reveal it and put it into your hand, then shuffle",
            "Search",
            "Don't search",
        )
        .by_rule();
        fn partner(q: &dyn api::Query, choice: &api::Choice, _: u32) -> api::Verdict {
            $crate::partner_with::named(q, choice, $name)
        }
        const PARTNER: Part = api::select::part(&(partner as api::SelectFn), 0, "");
        const FOUND: Selection = {
            let mut found = Selection::of(up_to(1), &[PARTNER]).called(concat!("card named ", $name));
            found.by_rule = true;
            found
        };
        fn search(g: &mut dyn api::Game, item: &api::StackItem) -> Result<(), api::Suspend> {
            $crate::partner_with::resolve(g, item, &ASK, FOUND)
        }
        $crate::partner_with::ability(search, $text)
    }};
}

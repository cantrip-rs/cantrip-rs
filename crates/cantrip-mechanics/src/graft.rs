//! Graft (CR 702.58a), a static ability and a triggered ability: "Graft N" means "This permanent enters with N +1/+1 counters
//! on it" and "Whenever another creature enters, if this permanent has a +1/+1 counter on it, you may move a +1/+1 counter from
//! this permanent onto that creature." Each instance works separately (CR 702.58b).
//!
//! A card with graft enters with its counters (`effects::enters_with_plus_one_counters::<N>`; `mana::enters_tapped_with_counters`
//! for a land that also enters tapped) and lists `graft` among its `abilities`. Cytoplast Root-Kin, Novijen Sages (graft 4),
//! Simic Initiate and Llanowar Reborn, a land (graft 1), print it.

use crate::effects::ask_may;
use crate::triggers::ANOTHER_CREATURE_ENTERS;
use crate::{targets, this_has_a_plus_one_counter};
use cantrip_api::*;

const ASK: Question = Question::new(
    "Graft",
    "move a +1/+1 counter onto the creature that entered?",
    "Graft: one +1/+1 counter from this permanent",
    "Move a counter",
    "Don't",
);

/// "You may move a +1/+1 counter from this permanent onto that creature" (CR 122.5), any player's creature, and one that has
/// stopped being a creature since: the ability is about that permanent. The choice is offered only while the counter can move (CR
/// 608.2d): both still on the battlefield (CR 400.7), and +1/+1 counters allowed on the one that entered (Solemnity).
fn move_a_counter(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Object(entered) = item.subject else { return Ok(()) };
    let can_move = targets::permanent(g, item.object)
        && targets::permanent(g, entered)
        && !g.counters_banned(entered, g.controller(entered), CounterKind::PlusOne);
    if can_move && ask_may(g, item.controller, item.object, Purpose::Ask(&ASK))? {
        g.move_counters(item.object, entered, CounterKind::PlusOne, 1);
    }
    Ok(())
}

/// The triggered ability of graft; `text` is the card's line. Its "if" is asked as the creature enters and again as the ability
/// resolves (CR 603.4), so one permanent with a single counter gives it to only one of several creatures that enter together.
pub const fn graft(text: &'static str) -> AbilityDef {
    triggered(ANOTHER_CREATURE_ENTERS, move_a_counter, text).condition(this_has_a_plus_one_counter)
}

//! "Reveal the first card you draw each turn. Whenever you reveal a [kind] card this way, draw a card." (CR 121.2, 701.20a,
//! 603.2): Rowen and Primitive Etchings. The first sentence is a static ability, `PlayRule::RevealFirstDraw`: the card is
//! revealed as it is drawn, whatever draws it, and nothing goes on the stack for that. The second is the triggered ability
//! here. It triggers on that same draw, so it waits until the whole of the effect that draws has resolved (Rowen's ruling of
//! 2004-10-04), and each of two such enchantments triggers for the one card they reveal (Primitive Etchings' ruling).

use cantrip_api::*;

use crate::history;

/// "The first card you draw each turn" (CR 121.2), as it is drawn, is one `kind` accepts: what `PlayRule::RevealFirstDraw`
/// has just revealed. The history holds the draws before the one being matched. The card is the trigger's subject, which
/// keeps it revealed until the ability leaves the stack (CR 701.20a).
fn you_reveal_the_first_draw(q: &dyn Query, me: &Asker, event: &Event, kind: fn(&dyn Query, ObjectId) -> bool) -> Option<Fired> {
    match event {
        Event::Drew { player, card } if *player == me.controller && history::drawn_this_turn(q, *player) == 0 && kind(q, *card) => {
            Fired::about(Target::Object(*card))
        }
        _ => None,
    }
}

/// "Whenever you reveal a basic land card this way" beside `PlayRule::RevealFirstDraw`. Rowen prints it.
pub const YOU_REVEAL_A_BASIC_LAND_CARD_THIS_WAY: Trigger =
    when_asked(EventMask::DREW, |q, me, event| you_reveal_the_first_draw(q, me, event, crate::lands::is_basic_land_card));

/// "Whenever you reveal a creature card this way" beside `PlayRule::RevealFirstDraw`. Primitive Etchings prints it.
pub const YOU_REVEAL_A_CREATURE_CARD_THIS_WAY: Trigger =
    when_asked(EventMask::DREW, |q, me, event| you_reveal_the_first_draw(q, me, event, |q, card| q.chars(card).is(CardType::Creature)));

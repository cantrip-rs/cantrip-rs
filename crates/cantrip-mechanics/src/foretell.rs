//! Foretell (CR 702.143a): "During your turn, you may pay {2} and exile this card from your hand face down. Cast it on a
//! later turn for its foretell cost." A special action (CR 116.2): no stack, nothing to respond to. Delayed Blast
//! Fireball and Saw It Coming print it.
//!
//! A card with foretell sets `foretell: Some(cost)` and lists `ABILITY`. The card is exiled face down (CR 702.143a; only
//! its owner may look at it) and its owner may cast it from there for the foretell cost on any later turn, with the card's
//! ordinary timing. "If this spell was foretold" is `was_foretold`, and "it becomes foretold" is `become_foretold`. Foretell given
//! to the cards in a player's hand is a rule of the permanent that gives it (`PlayRule::HandForetell`: Bohn, Beguiling Balladeer).

use cantrip_api::*;

/// The card, now face down in exile, becomes foretold (CR 702.143d): its owner may cast it for its foretell cost on any later turn,
/// whoever exiled it. A card with no foretell cost (a permanent that had copied The Foretold Soldier) can't be cast this way, and one
/// that did not reach exile is not foretold. Foretell's own special action and The Foretold Soldier's "it becomes foretold" use it.
pub fn become_foretold(g: &mut dyn Game, exiled: ObjectId) {
    let cost = g.card(g.obj(exiled).card).foretell;
    let owner = g.obj(exiled).owner;
    if cost.is_some() && g.obj(exiled).zone.is(ZoneKind::Exile) {
        g.allow_play(exiled, owner, PlayGrant { instead: cost, later_turns: true, ..PlayGrant::CAST });
    }
}

/// "If this spell was foretold" (CR 702.143c): the spell was a foretold card before it was cast. It was cast by the permission foretell's
/// special action gave the card, which no spell or ability caused and which therefore names the card itself; the plot action Fblthp,
/// Lost on the Range allows names the card so too, but takes it from the library and not the hand. A copy of the spell was not cast,
/// so it was not foretold (CR 707.10). Starnheim Unleashed and Poison the Cup ask it.
pub fn was_foretold(q: &dyn Query, spell: ObjectId) -> bool {
    let Some(by) = q.history().cast_of(spell).and_then(|cast| cast.granted_by()) else { return false };
    q.history()
        .all()
        .iter()
        .any(|r| matches!(r.event, Event::ZoneChange { new, from, to, .. } if new == by.object && from.is(ZoneKind::Hand) && to.is(ZoneKind::Exile)) && matches!(r.cause, Cause::Player(_)))
}

fn foretell(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let exiled = g.exile_face_down(&[item.object], None)[0];
    become_foretold(g, exiled);
    Ok(())
}

pub static ABILITY: AbilityDef = ability(cost("{2}"), foretell, "Foretell {2} (During your turn, you may pay {2} and exile this card from your hand face down. Cast it on a later turn for its foretell cost.)")
    .timing(Timing::OwnTurn)
    .from(ZoneKind::Hand)
    .special_action();

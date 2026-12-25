//! "If this spell's madness cost was paid" (CR 702.35). A card with madness states its cost in `CardDef::madness`, and the core
//! discards it into exile and offers the cast; this module answers whether a spell or permanent was cast that way.

use cantrip_api::*;

/// Whether the madness cost was paid for `id`: a spell, or the permanent a spell became as it resolved (CR 400.7, 608.3), cast as
/// a madness ability resolved (CR 702.35a), whatever the amount came to after effects changed the cost. A copy of the spell copies
/// it (CR 707.10, `history::cast_paid_for`); a permanent put onto the battlefield without being cast has none. True also while the
/// spell is being cast, before the cast is recorded: Avacyn's Judgment asks it as it divides its damage (CR 601.2d). Grave
/// Scrabbler and Welcome to the Fold ask it afterwards.
pub fn paid(q: &dyn Query, id: ObjectId) -> bool {
    crate::history::cast_paid_for(q, id).map_or_else(|| put_on_the_stack_by_madness(q, id), |(_, cast)| by_madness(cast))
}

/// `paid` of the object asking, for "when this creature enters, if its madness cost was paid" (CR 603.4).
pub fn this_was_paid(q: &dyn Query, asker: &Asker) -> bool {
    paid(q, asker.source)
}

/// The discarded card `card` as it is now, for an effect that refers to "the discarded card" (CR 400.7k, 702.35c): one madness
/// discarded into exile, whose madness ability then put it into the graveyard uncast, is the card in the graveyard; any other is
/// the object that was discarded. Pitchstone Wall and Currency Converter ask it of the card their trigger is about.
pub fn discarded_card_now(q: &dyn Query, card: ObjectId) -> ObjectId {
    let put_into_graveyard_uncast = |r: &Record| match r.event {
        Event::ZoneChange { old, new, to, .. } if old == card && to.is(ZoneKind::Graveyard) && by_madness(r) => Some(new),
        _ => None,
    };
    q.history().all().iter().rev().find_map(put_into_graveyard_uncast).unwrap_or(card)
}

/// Whether what `record` says was done by a madness ability resolving.
fn by_madness(record: &Record) -> bool {
    matches!(record.cause, Cause::Ability { ability, .. } if ability.is_madness())
}

/// Whether `spell`, which is being cast, was put on the stack by a madness ability resolving (CR 601.2a, 608.2g).
fn put_on_the_stack_by_madness(q: &dyn Query, spell: ObjectId) -> bool {
    q.history().all().iter().rev().any(|r| matches!(r.event, Event::ZoneChange { new, to, .. } if new == spell && to.is(ZoneKind::Stack)) && by_madness(r))
}

/// Whether `card`, in a graveyard, was discarded this turn (CR 701.9a), a card discarded with madness and not cast included (CR 702.35a):
/// that one went to exile, and its madness ability put it from there into the graveyard. A madness spell that was countered or
/// resolved went there as a spell and does not count. Shadow of the Grave asks it.
pub fn discarded_this_turn(q: &dyn Query, card: ObjectId) -> bool {
    q.history().discarded_this_turn(card) || q.history().this_turn().iter().any(|r| {
        matches!(r.event, Event::ZoneChange { new, from, to, .. } if new == card && from.is(ZoneKind::Exile) && to.is(ZoneKind::Graveyard)) && by_madness(r)
    })
}

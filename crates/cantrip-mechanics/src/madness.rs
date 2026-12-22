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

/// Whether what `record` says was done by a madness ability resolving.
fn by_madness(record: &Record) -> bool {
    matches!(record.cause, Cause::Ability { ability, .. } if ability.is_madness())
}

/// Whether `spell`, which is being cast, was put on the stack by a madness ability resolving (CR 601.2a, 608.2g).
fn put_on_the_stack_by_madness(q: &dyn Query, spell: ObjectId) -> bool {
    q.history().all().iter().rev().any(|r| matches!(r.event, Event::ZoneChange { new, to, .. } if new == spell && to.is(ZoneKind::Stack)) && by_madness(r))
}

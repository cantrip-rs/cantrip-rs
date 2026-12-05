//! Pairing (CR 702.95b-e): two creatures paired with each other by a soulbond ability (`cantrip_mechanics::soulbond`), "for
//! as long as both remain creatures on the battlefield under your control" (CR 702.95a). The pairs are kept apart from the
//! object rows (`GameState::pairs`), and a pair is a relation between the two objects it names, which end with them (CR
//! 400.7).
//!
//! A pair is broken the moment any of what CR 702.95e names happens, not when the state-based actions are next checked:
//! - another player gains control of either creature: as layer 2's controller is written (`ops::write_controller`), the one
//!   place a permanent's controller changes, so control that comes back does not bring the pair back;
//! - either stops being a creature, or leaves the battlefield - or phases out, which a "for as long as" duration tracking it
//!   can no longer see (CR 702.26f, 702.26b; and pairing is one, CR 702.95a): as combat is settled for the same changes
//!   (`settle`), at every event, every effect begun and every change with no event, so a creature that stops being one in
//!   the middle of a resolution is unpaired before the resolution goes on, and stays so though it becomes one again.
//!
//! Both creatures are then unpaired (CR 702.95b), and may be paired again. Free while nothing is paired.

use cantrip_api::*;

use crate::Cx;
use crate::layers::live;

/// Whether `id` may be in a pair as far as it alone goes: still the object it was, on the battlefield (phased in), and a
/// creature (CR 702.95c, 702.95e).
fn pairable(cx: &Cx, id: ObjectId) -> bool {
    live(cx.s(), id) && cx.s().obj(id).zone.is(ZoneKind::Battlefield) && cx.chars(id).is(CardType::Creature)
}

/// Pairs `creature` with `other` as a soulbond ability `player` controls resolves (CR 702.95a-b): both must still be
/// creatures on the battlefield under `player`'s control (CR 702.95c), and both unpaired, a creature being paired with one
/// other only (CR 702.95d). Whether they became paired.
pub fn pair(cx: &mut Cx, creature: ObjectId, other: ObjectId, player: PlayerId) -> bool {
    if creature == other {
        return false;
    }
    let ok = |cx: &Cx, id: ObjectId| pairable(cx, id) && cx.s().obj(id).controller == player && cx.s().paired_with(id).is_none();
    if !ok(cx, creature) || !ok(cx, other) {
        return false;
    }
    let mut pairs = cx.s().pairs.clone();
    pairs.push([creature, other]);
    cx.st().set_pairs(pairs);
    // What the pair gives each creature (CR 702.95b: "as long as [it] is paired") applies at once.
    cx.state_changed();
    true
}

/// Breaks the pair `id` is in, if any (CR 702.95e): another player gained control of it (`ops::write_controller`).
pub(crate) fn unpair(cx: &mut Cx, id: ObjectId) {
    if cx.s().paired_with(id).is_none() {
        return;
    }
    let pairs: Vec<[ObjectId; 2]> = cx.s().pairs.iter().copied().filter(|p| !p.contains(&id)).collect();
    cx.st().set_pairs(pairs);
}

/// Breaks every pair one of whose creatures is no longer a creature on the battlefield (CR 702.95e, 702.26f), the moment it
/// is not: asked wherever characteristics or zones may have changed, beside `ops::settle_combat`. Free while nothing is
/// paired.
pub(crate) fn settle(cx: &mut Cx) {
    if cx.s().pairs.is_empty() {
        return;
    }
    let kept: Vec<[ObjectId; 2]> = cx.s().pairs.iter().copied().filter(|&[a, b]| pairable(cx, a) && pairable(cx, b)).collect();
    if kept.len() != cx.s().pairs.len() {
        cx.st().set_pairs(kept);
    }
}

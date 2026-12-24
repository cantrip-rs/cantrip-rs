//! Kicker and multikicker (CR 702.33): an optional additional cost, paid once or any number of times. The cost and the
//! count of payments (`Obj::kicked`) are the core's (`CardDef::kicker`); what a card does with them is its own, except
//! "enters with a counter for each time it was kicked" (CR 702.33d, 614.1c), which Batroc, the Leaper (+1/+1) and
//! Everflowing Chalice (charge) print.
//!
//! "Kicker [cost 1] and/or [cost 2]" (CR 702.33b) is a `kicker` and an `and_or` beside it; `with_first` and `with_second` say which
//! was paid (CR 702.33f). Illuminate prints it.
//!
//! A card with it gives `enters_with_counters::<KIND>` as its `enters`, `KIND` being `CounterKind::X as usize`.

use cantrip_api::*;

/// Enters with a counter of kind `KIND` for each time it was kicked. An object put onto the battlefield without being
/// cast was never kicked and enters bare.
pub fn enters_with_counters<const KIND: usize>(g: &mut dyn Game, entering: &mut Entering) -> Result<(), Suspend> {
    entering.counters[KIND] += g.obj(entering.object).kicked as i32;
    Ok(())
}

/// A kicker whose cost is not mana (CR 702.33a: "Kicker - Sacrifice an artifact or creature"), a card's `optional_cost`.
/// It is announced as an optional cost is, by choosing between its two `labels` before any target, and paying it kicks the
/// spell once (CR 702.33d), so "if this spell was kicked" is the spell's `kicked`, as for any kicker. A kicker with mana is the
/// card's `kicker` instead.
pub const fn non_mana(cost: Cost) -> OptionalCost {
    OptionalCost { kicker: true, ..OptionalCost::new(cost) }
}

/// The second kicker of "Kicker [cost 1] and/or [cost 2]", which is "Kicker [cost 1], kicker [cost 2]" (CR 702.33b): the card's
/// `optional_cost`, its first being its `kicker`. Either, both or neither may be paid (CR 601.2b), and paying both kicks the spell
/// twice (CR 702.33d). `with_first` and `with_second` say which was paid.
pub const fn and_or(second: Cost) -> OptionalCost {
    non_mana(second)
}

/// "If this spell was kicked with its [cost 1] kicker" (CR 702.33f): the card's `kicker`, `item` a spell with a second (`and_or`).
/// A copy of the spell was kicked as it was (CR 707.10).
pub fn with_first(item: &StackItem) -> bool {
    item.kicked > item.paid
}

/// "If this spell was kicked with its [cost 2] kicker" (CR 702.33f): the card's `optional_cost` (`and_or`).
pub fn with_second(item: &StackItem) -> bool {
    item.paid > 0
}

/// An intervening "if it was kicked" / "if this creature was kicked" (CR 603.4, 702.33a), checked as the ability triggers and again
/// as it resolves; a permanent that has left the battlefield is judged by how it last existed there (CR 608.2h), kicked or not. Thieving
/// Skydiver, Blood-Sport Champion and Sun-Blessed Healer print it.
pub fn was_kicked(q: &dyn Query, asker: &Asker) -> bool {
    q.obj(asker.source).kicked > 0
}

/// Whether `spell`, any spell on the stack, was kicked (CR 702.33d): "whenever a player kicks a spell". The core counts every optional
/// cost given as `CardDef::kicker` or `non_mana` in `Obj::kicked` - buyback's, offspring's, squad's, replicate's and "you may
/// waterbend" too - and none of those is a kicker, so the face the spell was cast as (a copy's, for a copy that was cast) must print
/// one. A card asking of itself knows what its cost is and reads `kicked` alone. Saproling Infestation, Merfolk Falconer and
/// Risen Riptide print it.
pub fn spell_was_kicked(q: &dyn Query, spell: ObjectId) -> bool {
    let obj = q.obj(spell);
    obj.kicked > 0 && q.card(q.card_table().current(obj)).text.lines().any(|line| line.starts_with("Kicker") || line.starts_with("Multikicker"))
}

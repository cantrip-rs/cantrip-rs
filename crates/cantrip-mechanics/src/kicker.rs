//! Kicker and multikicker (CR 702.33): an optional additional cost, paid once or any number of times. The cost and the
//! count of payments (`Obj::kicked`) are the core's (`CardDef::kicker`); what a card does with them is its own, except
//! what several cards print: "enters with a counter for each time it was kicked" (CR 702.33d, 614.1c), which Batroc, the Leaper (+1/+1)
//! and Everflowing Chalice (charge) print, "if this creature was kicked, it enters with N +1/+1 counters on it" and "... and with [keyword]".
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

/// "If this creature was kicked, it enters with `N` +1/+1 counters on it" (CR 702.33d, 614.1c), for a single kicker: it was kicked
/// at most once, and an object put onto the battlefield without being cast was never kicked and enters bare. Gnarlid Colony and
/// Academy Drake print it with two, Baloth Gorger with three, Cragplate Baloth with four and Ardent Soldier with one.
pub fn enters_with_plus_one_counters_if_kicked<const N: i32>(g: &mut dyn Game, entering: &mut Entering) -> Result<(), Suspend> {
    if g.obj(entering.object).kicked > 0 {
        entering.counters[CounterKind::PlusOne as usize] += N;
    }
    Ok(())
}

/// "If this creature was kicked, it enters with `N` +1/+1 counters on it and with [keyword]" (CR 702.33d, 614.1c): `KEYWORDS`
/// (`Keywords::of(..).0`) are what it enters with (`Entering::keywords`), its own for as long as it stays on the battlefield, whatever it
/// becomes a copy of (Kavu Titan's 2004-10-04 ruling), and never those of another kicked permanent that becomes a copy of it. Duskwalker
/// (fear), Faerie Squadron (flying), Benalish Lancer (first strike) and Kavu Titan (trample) print it.
pub fn enters_with_plus_one_counters_and_keywords_if_kicked<const N: i32, const KEYWORDS: u128>(
    g: &mut dyn Game,
    entering: &mut Entering,
) -> Result<(), Suspend> {
    if g.obj(entering.object).kicked > 0 {
        entering.keywords = Keywords(entering.keywords.0 | KEYWORDS);
    }
    enters_with_plus_one_counters_if_kicked::<N>(g, entering)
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

/// `with_first` of `spell`, a spell on the stack, for "when you cast this spell, if it was kicked with its [cost 1] kicker"
/// (CR 603.4, 702.33f), asked before there is a `StackItem` of the ability. Wastescape Battlemage prints it.
pub fn spell_kicked_with_first(q: &dyn Query, spell: ObjectId) -> bool {
    let obj = q.obj(spell);
    obj.kicked > obj.paid
}

/// `spell_kicked_with_first` for the second kicker.
pub fn spell_kicked_with_second(q: &dyn Query, spell: ObjectId) -> bool {
    q.obj(spell).paid > 0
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
    q.obj(spell).kicked > 0 && prints_a_kicker(q, spell)
}

/// Whether `id` prints a kicker ability on the face its card shows, or was cast as (CR 702.33a), multikicker being one (CR 702.33c):
/// "card with a kicker ability". Murasa Sproutling prints it, and `spell_was_kicked` asks it of a spell.
pub fn prints_a_kicker(q: &dyn Query, id: ObjectId) -> bool {
    q.card(q.card_table().current(q.obj(id))).text.lines().any(|line| line.starts_with("Kicker") || line.starts_with("Multikicker"))
}

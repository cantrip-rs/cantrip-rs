//! Vanishing (CR 702.63), three abilities: "Vanishing N" means "This permanent enters with N time counters on it," "At the
//! beginning of your upkeep, if this permanent has a time counter on it, remove a time counter from it," and "When the last
//! time counter is removed from this permanent, sacrifice it" (CR 702.63a); vanishing without a number is the last two alone
//! (CR 702.63b). Each instance works separately (CR 702.63c). Dreamtide Whale prints vanishing 2; Aven Riftwatcher,
//! Calciderm, Chronozoa, Keldon Marauders, Lavacore Elemental and Reality Acid print it with a number, Tidewalker and Out
//! of Time without one (each puts its own time counters on it).
//!
//! A card with vanishing N gives `enters::<N>` as its `enters` and lists `UPKEEP` and `LAST_REMOVED` among its `abilities`.
//! The last time counter coming off triggers `LAST_REMOVED` however it comes off - the upkeep ability, or any other effect
//! or cost - and once however many come off together (CR 603.2c). With no time counter on it, neither triggered ability
//! does anything again until one is put on it (the ruling: a permanent whose sacrifice ability was countered stays).

use crate::triggers::YOUR_UPKEEP;
use cantrip_api::*;

const TIME: usize = CounterKind::Time as usize;

/// "This permanent enters with N time counters on it" (CR 702.63a, 614.1c): a replacement of how it enters.
pub fn enters<const N: i32>(_: &mut dyn Game, entering: &mut Entering) -> Result<(), Suspend> {
    entering.counters[TIME] += N;
    Ok(())
}

/// "If this permanent has a time counter on it": the intervening "if" (CR 603.4), asked as it triggers and again as it
/// resolves - of the permanent it was, so one that has left the battlefield since has none (CR 400.7).
fn has_a_time_counter(q: &dyn Query, asker: &Asker) -> bool {
    is_live(q, asker.source) && q.obj(asker.source).counters(CounterKind::Time) > 0
}

/// "If it had no time counters on it" (CR 603.4, 603.10a) of a creature that died, as it last was on the battlefield, so one
/// sacrificed as its last time counter came off had none: Chronozoa, Deadly Grub and Lost Auramancers print it. "Activate only
/// if it has no time counters on it" (CR 602.5b) of a permanent as it is now: Temple of Cyclical Time prints it.
pub fn had_no_time_counters(q: &dyn Query, asker: &Asker) -> bool {
    q.obj(asker.source).counters(CounterKind::Time) == 0
}

/// "Remove a time counter from it."
fn remove_a_time_counter(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.remove_counters(item.object, CounterKind::Time, 1);
    Ok(())
}

/// "Sacrifice it": the ability's controller sacrifices the permanent, if they still control it and it is still the same
/// object (CR 701.21a, 400.7 - the verb's).
fn sacrifice_it(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.sacrifice(item.controller, &[item.object]);
    Ok(())
}

pub const UPKEEP: AbilityDef = triggered(
    YOUR_UPKEEP,
    remove_a_time_counter,
    "Vanishing: at the beginning of your upkeep, if this permanent has a time counter on it, remove a time counter from it.",
)
.condition(has_a_time_counter);

pub const LAST_REMOVED: AbilityDef = triggered(
    when(EventMask::COUNTERS, intrinsic::last_time_counter_removed),
    sacrifice_it,
    "Vanishing: when the last time counter is removed from this permanent, sacrifice it.",
);

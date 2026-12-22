//! Level up [cost] (CR 702.87a): "[Cost]: Put a level counter on this permanent. Activate only as a sorcery." Hexdrinker
//! and the Rise of the Eldrazi levelers print it. The level symbols' abilities (CR 711.2) are the card's own statics, read from the
//! level counters.

use cantrip_api::*;

fn add_level(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if g.is_on_battlefield(item.object) && g.obj(item.object).became.is_none() {
        g.add_counters(item.object, CounterKind::Level, 1);
    }
    Ok(())
}

/// The number of level counters on `source`, as the layers see it.
pub fn levels(view: &dyn LayerQuery, source: ObjectId) -> i32 {
    view.state().obj(source).counters(CounterKind::Level)
}

pub const fn ability(cost: ManaCost, text: &'static str) -> AbilityDef {
    cantrip_api::ability(Cost::mana(cost), add_level, text)
        .sorcery_speed()
}

/// Whether `source` has at least `LOW` and at most `HIGH` level counters (CR 711.2a): its level symbol "LEVEL LOW-HIGH" is in
/// force while it does. `HIGH` is `i32::MAX` for an open band, "LEVEL LOW+" (CR 711.2b). Hedron-Field Purists ("LEVEL 1-4", "LEVEL 5+"),
/// Null Champion ("LEVEL 1-3", "LEVEL 4+") and Kabira Vindicator ("LEVEL 2-4", "LEVEL 5+") print such bands.
pub fn in_band<const LOW: i32, const HIGH: i32>(state: &GameState, source: ObjectId) -> bool {
    (LOW..=HIGH).contains(&state.obj(source).counters(CounterKind::Level))
}

/// A static ability's `affects` for the level symbol "LEVEL LOW-HIGH" on its own permanent (CR 711.2a, 613.1): `source`, while
/// `in_band`. Outside the band the ability is not there, so the layers never apply it (CR 613.1). Hedron-Field Purists and
/// Null Champion give their P/T this way.
pub fn this_in_band<const LOW: i32, const HIGH: i32>(view: &dyn LayerQuery, source: ObjectId, affected: ObjectId, _: &Chars) -> bool {
    affected == source && in_band::<LOW, HIGH>(view.state(), source)
}

/// The same band for an activated or triggered ability printed under a level symbol (CR 711.2a): the ability is there while the
/// asker's source is in the band "LEVEL LOW-HIGH". An activated ability takes it as its `condition`; a triggered one as its
/// `only_if`, asked only as the event happens: once on the stack the ability is independent of its source (CR 113.7a), so it is
/// not an intervening "if" (CR 603.4). Echo Mage's and Kazandu Tuskcaller's level abilities are printed this way.
pub fn band_condition<const LOW: i32, const HIGH: i32>(q: &dyn Query, asker: &Asker) -> bool {
    in_band::<LOW, HIGH>(q.state(), asker.source)
}

//! Bushido (CR 702.45): "Whenever this creature blocks or becomes blocked, it gets +N/+N until end of turn." One trigger for
//! each time it blocks or becomes blocked, however many creatures it blocks or is blocked by (CR 509.3a, 509.3c), and each
//! instance triggers separately (CR 702.45b). Jade Avenger and Toshiro Umezawa print it.
//!
//! A card with "Bushido N" lists `bushido::trigger::<N>("Bushido N (Whenever ...)")` among its `abilities`, once for each
//! printed instance; one that gives bushido lists it in `delayed` and adds it with `EffectKind::AddAbility` (Sensei
//! Golden-Tail). Where the text counts N ("bushido X, where X is the number of attacking creatures"), it lists
//! `bushido::counted(number, text)`, `number` a function of the state and the creature: `attacking_creatures` is that one.
//! What counts "each point of bushido it has" (Takeno, Samurai General) reads `points`.

use crate::triggers;
use cantrip_api::*;

/// "Bushido N" with N printed (CR 702.45a).
pub const fn trigger<const N: u32>(text: &'static str) -> AbilityDef {
    counted(printed::<N>, text)
}

/// "Bushido X", X the number `points` counts for the creature that has it, as the ability resolves (CR 608.2h).
pub const fn counted(points: fn(&GameState, ObjectId) -> u32, text: &'static str) -> AbilityDef {
    triggered(when_asked(EventMask(EventMask::BLOCKS.0 | EventMask::BECAME_BLOCKED.0), triggers::this_blocks_or_becomes_blocked), grow, text).bushido(points)
}

fn printed<const N: u32>(_: &GameState, _: ObjectId) -> u32 {
    N
}

/// "The number of attacking creatures" (CR 508.1k): Fumiko the Lowblood's X.
pub fn attacking_creatures(state: &GameState, _: ObjectId) -> u32 {
    state.attackers.len() as u32
}

/// "It gets +N/+N until end of turn" (CR 611.2a), N this instance's own number.
fn grow(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let points = g.triggered_ability(item.ability).and_then(|t| t.bushido).map_or(0, |n| n(g.state(), item.object)) as i32;
    if points != 0 {
        crate::pump(g, item.object, item.object, points, points);
    }
    Ok(())
}

/// The points of bushido a creature with these characteristics has: the N of each of its bushido abilities, printed or given
/// and not lost, added up (CR 702.45b; Takeno, Samurai General). `chars` are the creature's as the asker sees them, so a
/// static ability passes those its view gives (`LayerQuery::chars`).
pub fn points(cards: &CardTable, state: &GameState, creature: ObjectId, chars: &Chars) -> u32 {
    chars
        .abilities()
        .filter_map(|a| match cards.ability(a) {
            AbilityDef::Triggered(t) => t.bushido,
            _ => None,
        })
        .map(|n| n(state, creature))
        .sum()
}

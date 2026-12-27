//! Reinforce N—[cost] (CR 702.77a): "[Cost], Discard this card: Put N +1/+1 counters on target creature." Burrenton Bombardier,
//! Brighthearth Banneret, Bannerhide Krushok, Break Ties, Earthbrawn, Fowl Strike, Hunting Triad, Mosquito Guard and Rustic Clachan
//! print it with a fixed N, and Swell of Courage and Wren's Run Hydra with an announced X (CR 107.3).
//!
//! Reinforce is an activated ability that works from the hand at instant speed, so `from(ZoneKind::Hand)` and no sorcery
//! restriction. The card is discarded to pay, and the counters go on the target as the ability resolves (CR 608.2b): none
//! if the creature is no longer a legal target.
//!
//! A card with a fixed Reinforce lists `ability::<N>(mana, text)` among its `abilities`; one with X lists `x_ability(mana, text)`.

use crate::{effects, targets};
use cantrip_api::*;

/// "Reinforce N—[cost]" with a fixed N: put N +1/+1 counters on the target creature (CR 702.77a, 122.1a).
pub const fn ability<const N: i32>(cost: ManaCost, text: &'static str) -> AbilityDef {
    cantrip_api::ability(Cost::mana(cost).and(DISCARD_THIS), effects::plus_one_counters_on_target::<N>, text)
        .targets(&[targets::CREATURE])
        .from(ZoneKind::Hand)
}

/// "Put X +1/+1 counters on target creature", X being the number announced for the cost (CR 107.3, 702.77a): the counters
/// are the announced X, and none if the creature is no longer a legal target (CR 608.2b).
fn put_x_counters(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    g.add_counters(creature, CounterKind::PlusOne, i32::try_from(item.x).unwrap_or(i32::MAX));
    Ok(())
}

/// "Reinforce X—{X}[cost]" (CR 702.77a): as `ability`, with X announced when it is activated.
pub const fn x_ability(cost: ManaCost, text: &'static str) -> AbilityDef {
    cantrip_api::ability(Cost::mana(cost).and(DISCARD_THIS), put_x_counters, text)
        .targets(&[targets::CREATURE])
        .from(ZoneKind::Hand)
}

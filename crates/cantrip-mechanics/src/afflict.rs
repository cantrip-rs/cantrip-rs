//! Afflict (CR 702.130): "Afflict N" means "Whenever this creature becomes blocked, defending player loses N life." Each
//! instance triggers separately (CR 702.130b). Lazotep Sliver gives it to Slivers.
//!
//! A card with afflict lists `trigger::<N>(text)` among its `abilities`, or in its `delayed` to grant it.

use cantrip_api::*;

/// "Defending player loses N life", of an ability of the attacking creature (Silent Skimmer, 2, prints it without the keyword):
/// the player the creature attacked, or the controller of the planeswalker or protector of the battle it attacked (CR 508.5,
/// `Query::defending_player`), also once it has left combat or the battlefield. A loss of life, not damage (CR 119.3).
pub fn defending_player_loses<const N: i32>(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(defending) = g.defending_player(item.object) {
        g.lose_life(defending, N);
    }
    Ok(())
}

/// "Afflict N" (CR 702.130a); `text` is the ability's full text.
pub const fn trigger<const N: i32>(text: &'static str) -> AbilityDef {
    triggered(when(EventMask::BECAME_BLOCKED, crate::rampage::this_becomes_blocked), defending_player_loses::<N>, text)
}

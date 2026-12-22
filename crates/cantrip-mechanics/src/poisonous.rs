//! Poisonous (CR 702.70), a triggered ability: "Poisonous N" means "Whenever this creature deals combat damage to a
//! player, that player gets N poison counters." N counters whatever the damage was, and each instance triggers
//! separately (CR 702.70b). Virulent Sliver gives it to Slivers. Pit Scorpion's ability, which noncombat damage
//! triggers too, is `poison::on_damage_to_player`; toxic (CR 702.164) is no trigger.
//!
//! A card with poisonous lists `trigger::<N>(text)` among its `abilities`, or in its `delayed` to grant it.

use cantrip_api::*;

/// "Poisonous N" (CR 702.70a); `text` is the ability's full text.
pub const fn trigger<const N: u32>(text: &'static str) -> AbilityDef {
    triggered(when(EventMask::DAMAGE, crate::triggers::deals_combat_damage_to_player_subject), crate::poison::give::<N>, text)
}

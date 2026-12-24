//! Renown (CR 702.112), a triggered ability: "When this creature deals combat damage to a player, if it isn't renowned, put N
//! +1/+1 counters on it and it becomes renowned." Topan Freeblade, Rhox Maulers and Relic Seeker print it.
//!
//! Renowned is a designation (CR 702.112b), the core's `Marks::renowned`: no ability and no copiable value, kept until the
//! permanent leaves the battlefield. So a creature that becomes a copy of a renowned one is not renowned, a renowned one that
//! loses its abilities stays renowned, and one that leaves and comes back is a new object that is not (CR 400.7).
//!
//! - Renown N is `renown::<N>(text)` among a card's `abilities`; a card that prints it twice lists it twice (CR 702.112c).
//! - "If it's renowned" as an intervening "if" (CR 603.4) is `.condition(renown::this_is_renowned)`.
//! - "As long as this creature is renowned" is a static ability that affects `renown::itself_while_renowned`.
//! - "Becomes renowned" is `Event::Renowned`, which a trigger watches with `EventMask::RENOWNED`.

use crate::triggers::deals_combat_damage_to_player;
use cantrip_api::*;

/// "If this creature is renowned", of the ability's source (CR 702.112b), as it last was on the battlefield if it has left (CR
/// 608.2h). Consul's Lieutenant and Scab-Clan Berserker print it.
pub fn this_is_renowned(q: &dyn Query, asker: &Asker) -> bool {
    q.is_renowned(asker.source)
}

/// "If it isn't renowned" (CR 702.112a): renown's intervening "if".
fn this_is_not_renowned(q: &dyn Query, asker: &Asker) -> bool {
    !q.is_renowned(asker.source)
}

/// "As long as this creature is renowned, it ..." (CR 702.112b, 611.3a) as the objects a static ability affects. Goblin Glory
/// Chaser and Honored Hierarch print it.
pub fn itself_while_renowned(view: &dyn LayerQuery, source: ObjectId, affected: ObjectId, _: &Chars) -> bool {
    affected == source && view.state().obj(source).marks.renowned
}

/// "Put N +1/+1 counters on it and it becomes renowned" (CR 702.112a): the core's `Game::renown`, which does nothing to a
/// creature that has left the battlefield (the rulings).
fn become_renowned<const N: i32>(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.renown(item.object, N);
    Ok(())
}

/// Renown `N` (CR 702.112a), with the card's text of it. The intervening "if" is asked as the damage is dealt and again as the
/// ability resolves (CR 603.4), so the second of two instances does nothing (CR 702.112c).
pub const fn renown<const N: i32>(text: &'static str) -> AbilityDef {
    triggered(when(EventMask::DAMAGE, deals_combat_damage_to_player), become_renowned::<N>, text).condition(this_is_not_renowned)
}

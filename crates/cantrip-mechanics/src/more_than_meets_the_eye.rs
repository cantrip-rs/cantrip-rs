//! More Than Meets the Eye [cost] (CR 702.162a): "You may cast this card converted by paying [cost] rather than its mana cost."
//! A static ability that works in any zone the spell may be cast from: an alternative cost (CR 118.9), not a permission of its
//! own, so from a graveyard, exile or a library it needs another effect that lets the card be cast.
//!
//! A card with it lists `way(cost, text)` among its `ways`. The core casts the card for such a way with its back face up
//! (`WayKind::casts_back_face`, shared with disturb): on the stack it has only that face's characteristics (CR 712.8a), but the
//! front face's mana value (CR 202.3b), and the permanent enters converted.

use cantrip_api::*;

/// The alternative cost of More Than Meets the Eye: cast converted for `cost` (CR 118.9, 702.162a). Every card with the keyword
/// lists it: Ultra Magnus, Tactician, Blitzwing, Cruel Tormentor, Arcee, Sharpshooter and the other Transformers.
pub const fn way(cost: ManaCost, text: &'static str) -> WayDef {
    cantrip_api::way(Cost::mana(cost), ZoneKind::Hand, text).kind(WayKind::MoreThanMeetsTheEye)
}

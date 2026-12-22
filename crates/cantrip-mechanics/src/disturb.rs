//! Disturb [cost] (CR 702.146a): "You may cast this card transformed from your graveyard by paying [cost] rather than its
//! mana cost." The spell has its back face up (CR 712.8a): it has that face's characteristics alone (CR 712.6b), and is
//! cast when that face could be (CR 712.8c), with that face's targets - an Aura back face takes what it will enchant as it
//! is cast (CR 303.4a) - while its mana value is the front face's (CR 202.3b). It resolves with its back face up (CR 702.146b).
//! The engine does all of that for a way marked `WayKind::Disturb`; Mirrorhall Mimic, Faithbound Judge, Malevolent
//! Hermit and Dennick, Pious Apprentice are among the cards that print it.
//!
//! A card with disturb is a double-faced card. Its front face lists the way and names the back, and what it says of being
//! put into a graveyard is a shared replacement of the back face:
//!
//! ```ignore
//! pub static BACK: CardDef = CardDef { replacements: &[EXILE_INSTEAD_OF_GRAVEYARD], ..oracle::HOOK_HAUNT_DRIFTER };
//! pub static CARD: CardDef = CardDef {
//!     ways: &[disturb::way(cost("{1}{U}"), "Disturb {1}{U}")],
//!     back: Some(&BACK),
//!     ..oracle::BAITHOOK_ANGLER
//! };
//! ```
//!
//! Disturb does not exile the card itself, as flashback does: the back face's own text
//! (`replacements::EXILE_INSTEAD_OF_GRAVEYARD`) is what does, so a permanent turned to its front face dies as any other.

use cantrip_api::*;

/// The alternative cost of disturb: cast transformed from the graveyard for `cost` (CR 118.9, 702.146a).
pub const fn way(cost: Cost, text: &'static str) -> WayDef {
    cantrip_api::way(cost, ZoneKind::Graveyard, text).kind(WayKind::Disturb)
}

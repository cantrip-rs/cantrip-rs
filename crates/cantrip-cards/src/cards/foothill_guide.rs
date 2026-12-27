use cantrip_api::*;
use cantrip_mechanics::{morph, protection};
use cantrip_oracle as oracle;

/// "Protection from Goblins" (CR 702.16a): damage, targeting, blocking, and enchanting or equipping by a Goblin do not work against it.
/// Morph {W} (CR 702.37a).
pub static CARD: CardDef = CardDef {
    ways: &[morph::way(Cost::mana(mana("{W}")), "Morph {W}")],
    statics: &[protection::from_subtype::<{ Subtype::Goblin as u16 }>("Protection from Goblins")],
    ..oracle::FOOTHILL_GUIDE
};

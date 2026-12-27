use cantrip_api::*;
use cantrip_mechanics::{morph, protection};
use cantrip_oracle as oracle;

/// "Protection from Clerics" (CR 702.16a): this creature cannot be blocked, targeted, damaged, enchanted, or equipped by a
/// Cleric. Morph {4}{B} (CR 702.37a).
pub static CARD: CardDef = CardDef {
    ways: &[morph::way(Cost::mana(mana("{4}{B}")), "Morph {4}{B}")],
    statics: &[protection::from_subtype::<{ Subtype::Cleric as u16 }>("Protection from Clerics")],
    ..oracle::FALLEN_CLERIC
};

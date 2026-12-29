use cantrip_api::*;
use cantrip_mechanics::{morph, protection};
use cantrip_oracle as oracle;

/// "Protection from Beasts" (CR 702.16): a static, no targets.
pub static CARD: CardDef = CardDef {
    ways: &[morph::way(Cost::mana(mana("{2}{U}")), "Morph {2}{U}")],
    statics: &[protection::from_subtype::<{ Subtype::Beast as u16 }>("Protection from Beasts")],
    ..oracle::RIPTIDE_BIOLOGIST
};

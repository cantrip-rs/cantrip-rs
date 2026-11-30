use cantrip_api::*;
use cantrip_mechanics::{mana, triggers};
use cantrip_oracle as oracle;

/// "({T}: Add {R} or {G}.)" comes from its basic land types Mountain and Forest (CR 305.6); "This land enters tapped."
/// (CR 614.1d) and "Cycling {2}" (CR 702.29a) are the shared tapped entry and cycling ability.
pub static CARD: CardDef = CardDef {
    abilities: &[triggers::cycling(mana("{2}"), "Cycling {2} ({2}, Discard this card: Draw a card.)")],
    enters: Some(mana::enters_tapped),
    ..oracle::SHELTERED_THICKET
};

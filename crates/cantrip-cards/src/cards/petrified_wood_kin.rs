use cantrip_api::*;
use cantrip_mechanics::{bloodthirst::BLOODTHIRST_X, protection};
use cantrip_oracle as oracle;

/// "This spell can't be countered" is the core's `Keyword::CantBeCountered`, read from the card's JSON. The protection (CR 702.16b) works
/// only on the battlefield (CR 113.6), so an instant may target the spell.
pub static CARD: CardDef = CardDef {
    abilities: &[BLOODTHIRST_X],
    statics: &[protection::from_type::<{ CardType::Instant as u8 }>("Protection from instants")],
    ..oracle::PETRIFIED_WOOD_KIN
};

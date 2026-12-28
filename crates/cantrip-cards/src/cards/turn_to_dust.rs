use cantrip_api::*;
use cantrip_mechanics::{mana, targets};
use cantrip_oracle as oracle;

/// "Destroy target Equipment. Add {G}." (CR 701.8a, 106.4, 608.2b)
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::EQUIPMENT], mana::destroy_first_target_then_add::<{ Mana::G as u8 }, 1>),
    ..oracle::TURN_TO_DUST
};

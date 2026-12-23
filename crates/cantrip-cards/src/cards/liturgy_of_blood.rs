use cantrip_api::*;
use cantrip_mechanics::{mana, targets};
use cantrip_oracle as oracle;

/// "Destroy target creature. Add {B}{B}{B}." (`mana::destroy_first_target_then_add`): the creature is destroyed first, then three
/// black go into the pool. With its only target illegal the spell does nothing (CR 608.2b).
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], mana::destroy_first_target_then_add::<{ Mana::B as u8 }, 3>),
    ..oracle::LITURGY_OF_BLOOD
};

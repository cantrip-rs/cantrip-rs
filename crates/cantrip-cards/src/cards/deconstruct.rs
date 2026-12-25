use cantrip_api::*;
use cantrip_mechanics::{mana, targets};
use cantrip_oracle as oracle;

/// "Destroy target artifact. Add {G}{G}{G}." (`mana::destroy_first_target_then_add`): the artifact is destroyed first, then three
/// green go into the pool. With its only target illegal the spell does nothing (CR 608.2b).
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::ARTIFACT], mana::destroy_first_target_then_add::<{ Mana::G as u8 }, 3>),
    ..oracle::DECONSTRUCT
};

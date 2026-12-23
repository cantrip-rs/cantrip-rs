use cantrip_api::*;
use cantrip_mechanics::{mana, targets};
use cantrip_oracle as oracle;

/// "Destroy target land. Add {R}{R}." (`mana::destroy_first_target_then_add`): the land is destroyed first, then two red go into
/// the pool. With its only target illegal the spell does nothing (CR 608.2b).
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::LAND], mana::destroy_first_target_then_add::<{ Mana::R as u8 }, 2>),
    ..oracle::SEISMIC_SPIKE
};

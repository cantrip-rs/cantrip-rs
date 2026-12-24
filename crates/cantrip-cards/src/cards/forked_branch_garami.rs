use cantrip_api::*;
use cantrip_mechanics::soulshift;
use cantrip_oracle as oracle;

/// "Soulshift 4, soulshift 4": two instances, and each triggers separately (CR 702.46b).
pub static CARD: CardDef = CardDef {
    abilities: &[soulshift::trigger::<4>("Soulshift 4"), soulshift::trigger::<4>("Soulshift 4")],
    ..oracle::FORKED_BRANCH_GARAMI
};

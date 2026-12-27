use cantrip_api::*;
use cantrip_mechanics::{devoid, effects, targets};
use cantrip_oracle as oracle;

/// "Exile target creature and target land" (CR 701.13a, 608.2b): each target still legal on resolution is exiled; the other one
/// is left alone if it became illegal. Devoid is colorless (CR 702.114a).
pub static CARD: CardDef = CardDef {
    colors: devoid::COLORS,
    spell: spell(&[targets::CREATURE, targets::LAND], effects::exile_targets),
    ..oracle::GRIP_OF_DESOLATION
};

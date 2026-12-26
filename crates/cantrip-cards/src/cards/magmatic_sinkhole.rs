use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Magmatic Sinkhole deals 5 damage to target creature or planeswalker." Delve is the core's (CR 702.66a).
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE_OR_PLANESWALKER], effects::damage_first_target::<5>),
    ..oracle::MAGMATIC_SINKHOLE
};

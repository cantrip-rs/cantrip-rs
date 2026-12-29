use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Pierce the Sky deals 7 damage to target creature with flying." (CR 120.3, 608.2b).
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE_WITH_FLYING], effects::damage_first_target::<7>),
    ..oracle::PIERCE_THE_SKY
};

use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Shredding Winds deals 7 damage to target creature with flying." (CR 120.3)
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE_WITH_FLYING], effects::damage_first_target::<7>),
    ..oracle::SHREDDING_WINDS
};

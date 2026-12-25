use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers::THIS_DIES};
use cantrip_oracle as oracle;

/// "When this creature dies, it deals 2 damage to target creature" (CR 120.3, 603.10a, 608.2b): the creature as it last existed
/// is the source. Any creature is a legal target, its controller's included (CR 115.1).
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(THIS_DIES, effects::damage_first_target::<2>, "When this creature dies, it deals 2 damage to target creature.")
        .targets(&[targets::CREATURE])],
    ..oracle::BOGARDAN_FIREFIEND
};

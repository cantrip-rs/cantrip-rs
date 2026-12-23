use cantrip_api::*;
use cantrip_mechanics::effects::damage_target_and_you;
use cantrip_mechanics::targets;
use cantrip_mechanics::triggers::THIS_ENTERS;
use cantrip_oracle as oracle;

/// "When this creature enters, it deals 1 damage to target creature and 1 damage to you." One instruction with one target
/// (CR 608.2b-c): when the creature is gone as it resolves, nothing is dealt, not even the 1 to you.
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(THIS_ENTERS, damage_target_and_you::<1, 1>, "When this creature enters, it deals 1 damage to target creature and 1 damage to you.").targets(&[targets::CREATURE]),
    ],
    ..oracle::FORGE_DEVIL
};

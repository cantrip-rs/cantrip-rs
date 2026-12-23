use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::targets;
use cantrip_mechanics::triggers::THIS_ENTERS;
use cantrip_oracle as oracle;

/// "When this creature enters, it deals 3 damage to target creature you control." One target (CR 601.2c, 608.2b): if that
/// creature is gone as the ability resolves, nothing is dealt.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        effects::damage_first_target::<3>,
        "When this creature enters, it deals 3 damage to target creature you control.",
    )
    .targets(&[targets::CREATURE_YOU_CONTROL])],
    ..oracle::WHIPTAIL_MOLOCH
};

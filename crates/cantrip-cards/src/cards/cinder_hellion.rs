use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::targets;
use cantrip_mechanics::triggers::THIS_ENTERS;
use cantrip_oracle as oracle;

/// "When this creature enters, it deals 2 damage to target opponent or planeswalker." One target (CR 601.2c, 608.2b): if it is
/// gone as the ability resolves, nothing is dealt.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        effects::damage_first_target::<2>,
        "When this creature enters, it deals 2 damage to target opponent or planeswalker.",
    )
    .targets(&[targets::OPPONENT_OR_PLANESWALKER])],
    ..oracle::CINDER_HELLION
};

use cantrip_api::*;
use cantrip_mechanics::effects::damage_first_target_by_creatures_you_control;
use cantrip_mechanics::targets;
use cantrip_mechanics::triggers::THIS_ENTERS;
use cantrip_oracle as oracle;

/// "When this creature enters, it deals damage to target opponent or planeswalker equal to the number of creatures you control."
/// The creatures are counted as the ability resolves, this creature included while it is still on the battlefield (CR 608.2h).
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        damage_first_target_by_creatures_you_control,
        "When this creature enters, it deals damage to target opponent or planeswalker equal to the number of creatures you control.",
    )
    .targets(&[targets::OPPONENT_OR_PLANESWALKER])],
    ..oracle::GRUESOME_SCOURGER
};

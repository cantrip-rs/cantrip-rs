use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "Each other creature you control gets +1/+0 until end of turn" (CR 611.2c): the creatures you control as the ability resolves;
/// one that enters later does not get it.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ATTACKS,
        effects::other_creatures_you_control_get::<1, 0>,
        "Whenever Zhang He attacks, each other creature you control gets +1/+0 until end of turn.",
    )],
    ..oracle::ZHANG_HE_WEI_GENERAL
};

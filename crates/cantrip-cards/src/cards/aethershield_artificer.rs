use cantrip_api::*;
use cantrip_mechanics::triggers::BEGINNING_OF_YOUR_COMBAT;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        BEGINNING_OF_YOUR_COMBAT,
        effects::target_creature_gets_and_gains_indestructible::<2, 2>,
        "At the beginning of combat on your turn, target artifact creature you control gets +2/+2 and gains indestructible until end of turn.",
    )
    .targets(&[targets::ARTIFACT_CREATURE_YOU_CONTROL])],
    ..oracle::AETHERSHIELD_ARTIFICER
};

use cantrip_api::*;
use cantrip_mechanics::triggers::BEGINNING_OF_YOUR_COMBAT;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        BEGINNING_OF_YOUR_COMBAT,
        effects::target_creature_gets::<2, 0>,
        "At the beginning of combat on your turn, target artifact creature you control gets +2/+0 until end of turn.",
    )
    .targets(&[targets::ARTIFACT_CREATURE_YOU_CONTROL])],
    ..oracle::WELDFAST_ENGINEER
};

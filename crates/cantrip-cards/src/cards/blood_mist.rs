use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "At the beginning of combat on your turn, target creature you control gains double strike until end of turn." (CR 507, 702.4)
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::BEGINNING_OF_YOUR_COMBAT,
        effects::target_gains_double_strike,
        "At the beginning of combat on your turn, target creature you control gains double strike until end of turn.",
    )
    .targets(&[targets::CREATURE_YOU_CONTROL])],
    ..oracle::BLOOD_MIST
};

use cantrip_api::*;
use cantrip_mechanics::{devoid, effects, targets, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "When this creature enters, another target creature you control gains hexproof until end of turn" (CR 702.11b, 611.2a).
pub static CARD: CardDef = CardDef {
    colors: devoid::COLORS,
    abilities: &[triggered(
        THIS_ENTERS,
        effects::first_target_gains_hexproof,
        "When this creature enters, another target creature you control gains hexproof until end of turn.",
    )
    .targets(&[targets::OTHER_CREATURE_YOU_CONTROL])],
    ..oracle::VOID_GRAFTER
};

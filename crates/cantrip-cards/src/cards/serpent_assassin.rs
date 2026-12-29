use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "When this creature enters, you may destroy target nonblack creature." (CR 603.3d, 701.8a, 608.2b)
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        effects::may_destroy_first_target,
        "When this creature enters, you may destroy target nonblack creature.",
    )
    .targets(&[targets::NONBLACK_CREATURE])],
    ..oracle::SERPENT_ASSASSIN
};

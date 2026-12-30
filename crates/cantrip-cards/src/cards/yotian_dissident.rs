use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "Whenever an artifact you control enters, put a +1/+1 counter on target creature you control" (CR 603.3d, 603.6a): the
/// artifact may be this creature itself, should it enter as one.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::ARTIFACT_YOU_CONTROL_ENTERS,
        effects::plus_one_counter_on_target,
        "Whenever an artifact you control enters, put a +1/+1 counter on target creature you control.",
    )
    .targets(&[targets::CREATURE_YOU_CONTROL])],
    ..oracle::YOTIAN_DISSIDENT
};

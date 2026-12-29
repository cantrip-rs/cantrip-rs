use cantrip_api::*;
use cantrip_mechanics::{exile_and_return_target_0, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOUR_END_STEP,
        exile_and_return_target_0,
        "At the beginning of your end step, exile up to one target artifact or creature you control, then return that card to the battlefield under its owner's control.",
    )
    .targets(&[up_to_one(targets::ARTIFACT_OR_CREATURE_YOU_CONTROL.filter)])],
    ..oracle::TELEPORTATION_CIRCLE
};

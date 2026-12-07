use cantrip_api::*;
use cantrip_mechanics::{effects, triggers::ARTIFACT_YOU_CONTROL_ENTERS};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        ARTIFACT_YOU_CONTROL_ENTERS,
        effects::damage_each_opponent_n::<1>,
        "Whenever an artifact you control enters, this creature deals 1 damage to each opponent.",
    )],
    ..oracle::RECKLESS_FIREWEAVER
};

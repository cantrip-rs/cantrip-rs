use cantrip_api::*;
use cantrip_mechanics::exile_target_until_leaves_effect;
use cantrip_mechanics::targets;
use cantrip_mechanics::triggers::THIS_ENTERS;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        exile_target_until_leaves_effect,
        "When this creature enters, exile target artifact or creature an opponent controls until this creature leaves the battlefield.",
    )
    .targets(&[targets::ARTIFACT_OR_CREATURE_AN_OPPONENT_CONTROLS])],
    ..oracle::VAULT_GUARDSMAN
};

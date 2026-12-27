use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::triggers::THIS_ENTERS;
use cantrip_oracle as oracle;

/// "Other artifact you control" (CR 115.1, 109.1): an artifact on the battlefield under the ability's controller, not its source.
fn other_artifact_you_control(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    matches!(t, Target::Object(id) if id != asker.source && q.state().battlefield().contains(&id)
        && q.controller(id) == asker.controller && q.chars(id).is(CardType::Artifact))
}

/// The scry is done with no target chosen too; with a chosen target that is no longer legal the ability does not resolve (CR 608.2b).
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        effects::return_first_target_to_hand_then_scry::<1>,
        "When this creature enters, return up to one other target artifact you control to its owner's hand. Scry 1.",
    )
    .targets(&[up_to_one(other_artifact_you_control)])],
    ..oracle::NOBODY
};

use cantrip_api::*;
use cantrip_mechanics::{copy, entwine, targets};
use cantrip_oracle as oracle;

fn nonartifact_creature_you_control(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    (targets::NONARTIFACT_CREATURE.filter)(q, asker, t) && matches!(t, Target::Object(id) if q.controller(id) == asker.controller)
}

/// "Target nonartifact creature you control" (CR 115.1, 109.5).
const NONARTIFACT_CREATURE_YOU_CONTROL: TargetSpec = target(nonartifact_creature_you_control);

static MODAL: ModalDef = entwine::modal(&[
    mode(copy::create_token_copy_of_target, "Create a token that's a copy of target artifact creature you control.")
        .targets(&[targets::ARTIFACT_CREATURE_YOU_CONTROL]),
    mode(copy::create_token_copy_of_target, "Create a token that's a copy of target nonartifact creature you control.")
        .targets(&[NONARTIFACT_CREATURE_YOU_CONTROL]),
]);

/// "Entwine {2}{U}" (CR 702.42a).
pub static CARD: CardDef = CardDef {
    spell: Some(SpellDef::MODAL),
    modal: Some(&MODAL),
    optional_cost: Some(entwine::cost(cost("{2}{U}"))),
    labels: &["Cast without entwine (choose one)", "Entwine {2}{U} (choose both)"],
    ..oracle::MIRAGE_MOCKERY
};

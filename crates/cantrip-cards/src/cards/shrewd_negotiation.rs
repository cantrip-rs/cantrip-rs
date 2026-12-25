use cantrip_api::*;
use cantrip_mechanics::{exchange, targets};
use cantrip_oracle as oracle;

/// "Artifact or creature you don't control".
fn artifact_or_creature_you_dont_control(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    (targets::ARTIFACT_OR_CREATURE.filter)(q, asker, t) && matches!(t, Target::Object(id) if q.controller(id) != asker.controller)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::ARTIFACT_YOU_CONTROL, target(artifact_or_creature_you_dont_control)], exchange::control_of_two_targets),
    ..oracle::SHREWD_NEGOTIATION
};

use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Target artifact, creature, or land you control" (CR 115.1): one of your own permanents of those types, never an opponent's.
fn artifact_creature_or_land_you_control(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    (targets::ARTIFACT_CREATURE_OR_LAND.filter)(q, asker, t) && matches!(t, Target::Object(id) if q.controller(id) == asker.controller)
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{B}"), effects::destroy_first_target, "{B}: Destroy target artifact, creature, or land you control.")
        .targets(&[target(artifact_creature_or_land_you_control)])],
    ..oracle::RATS_OF_RATH
};

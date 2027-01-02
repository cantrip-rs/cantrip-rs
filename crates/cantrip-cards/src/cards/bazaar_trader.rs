use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "artifact, creature, or land you control" (CR 115.1): a permanent on the battlefield that you control and that is one of those
/// types.
fn artifact_creature_or_land_you_control(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    let Target::Object(id) = t else { return false };
    (targets::ARTIFACT_CREATURE_OR_LAND.filter)(q, asker, t) && q.controller(id) == asker.controller
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        TAP,
        // The shared effect gives the permanent to the targeted player, here any player.
        effects::target_opponent_gains_control_of_target,
        "{T}: Target player gains control of target artifact, creature, or land you control.",
    )
    .targets(&[targets::PLAYER, target(artifact_creature_or_land_you_control)])],
    ..oracle::BAZAAR_TRADER
};

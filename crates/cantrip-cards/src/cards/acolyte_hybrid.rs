use cantrip_api::*;
use cantrip_mechanics::{targets, triggers};
use cantrip_oracle as oracle;

/// "Destroy up to one target artifact. If an artifact is destroyed this way, its controller draws a card." (CR 701.8, 608.2h): the
/// player who controlled it as it was destroyed draws, and only if it really was destroyed (not indestructible or regenerated).
fn destroy_an_artifact_its_controller_draws(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(artifact) = targets::object(g, item, 0) else { return Ok(()) };
    let controller = g.controller(artifact);
    if !g.destroy_all(&[artifact]).is_empty() {
        g.draw(controller, 1);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ATTACKS,
        destroy_an_artifact_its_controller_draws,
        "Heavy Rock Cutter \u{2014} Whenever this creature attacks, destroy up to one target artifact. If an artifact is destroyed this way, its controller draws a card.",
    )
    .targets(&[targets::ARTIFACT.between(0, 1)])],
    ..oracle::ACOLYTE_HYBRID
};

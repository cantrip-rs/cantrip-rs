use cantrip_api::*;
use cantrip_mechanics::{destroy_target, targets};
use cantrip_oracle as oracle;

/// "Destroy target artifact. Smash to Smithereens deals 3 damage to that artifact's controller." (CR 608.2h): the controller
/// as the artifact was last on the battlefield. Nothing happens when the target is gone (CR 608.2b).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(artifact) = destroy_target(g, item, 0) else { return Ok(()) };
    g.end_sentence();
    g.damage(item.object, Target::Player(g.controller(artifact)), 3);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::ARTIFACT], effect),
    ..oracle::SMASH_TO_SMITHEREENS
};

use cantrip_api::*;
use cantrip_mechanics::{delayed, targets};
use cantrip_oracle as oracle;

/// "{3}{B}: Destroy target blocking creature at end of combat." (CR 603.7, 603.7c, 509.1): the creature is the one chosen as the
/// ability is activated, and the delayed destruction is set up about it as the ability resolves. Activated in the end of combat step,
/// the destruction waits for the next end of combat step (the card's ruling).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    delayed::at_end_of_combat(g, item, 0, Target::Object(creature));
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{3}{B}"), effect, "{3}{B}: Destroy target blocking creature at end of combat.").targets(&[targets::BLOCKING_CREATURE])],
    delayed: &[delayed::destroy_that_at_end_of_combat("Destroy target blocking creature at end of combat.")],
    ..oracle::SILENT_ASSASSIN
};

use cantrip_api::*;
use cantrip_mechanics::{artifacts_you_control, destroy_target, targets};
use cantrip_oracle as oracle;

/// "Destroy target creature. If you control an artifact, Unlicensed Disintegration deals 3 damage to that creature's
/// controller." (CR 608.2c, 608.2h): the artifact is looked for after the creature is destroyed, and the controller is the one
/// the creature had as it was destroyed. An indestructible creature still has its controller dealt the damage, and an illegal
/// target resolves nothing (the rulings).
fn disintegrate(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = destroy_target(g, item, 0) else { return Ok(()) };
    g.end_sentence();
    if artifacts_you_control(g, item.controller) >= 1 {
        g.damage(item.object, Target::Player(g.controller(creature)), 3);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::CREATURE], disintegrate), ..oracle::UNLICENSED_DISINTEGRATION };

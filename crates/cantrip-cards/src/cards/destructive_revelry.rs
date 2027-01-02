use cantrip_api::*;
use cantrip_mechanics::{destroy_target, targets};
use cantrip_oracle as oracle;

/// "Destroy target artifact or enchantment. Destructive Revelry deals 2 damage to that permanent's controller." (CR 608.2h): the
/// controller as the permanent was last on the battlefield. Nothing happens when the target is gone (CR 608.2b).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(permanent) = destroy_target(g, item, 0) else { return Ok(()) };
    g.end_sentence();
    g.damage(item.object, Target::Player(g.controller(permanent)), 2);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::ARTIFACT_OR_ENCHANTMENT], effect),
    ..oracle::DESTRUCTIVE_REVELRY
};

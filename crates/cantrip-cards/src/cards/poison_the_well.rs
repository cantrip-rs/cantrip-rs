use cantrip_api::*;
use cantrip_mechanics::{destroy_target, targets};
use cantrip_oracle as oracle;

/// "Destroy target land. Poison the Well deals 2 damage to that land's controller." (CR 608.2h): the player who controls the land
/// as the damage is dealt, or who last controlled it once it has left the battlefield. With its target gone the spell doesn't resolve
/// (CR 608.2b).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(land) = destroy_target(g, item, 0) else { return Ok(()) };
    g.end_sentence();
    g.damage(item.object, Target::Player(g.controller(land)), 2);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::LAND], effect),
    ..oracle::POISON_THE_WELL
};

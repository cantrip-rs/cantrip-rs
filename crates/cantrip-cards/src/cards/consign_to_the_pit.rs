use cantrip_api::*;
use cantrip_mechanics::{destroy_target, targets};
use cantrip_oracle as oracle;

/// "Destroy target creature. Consign to the Pit deals 2 damage to that creature's controller." (CR 608.2h): the player who controlled
/// the creature as it was destroyed, read from its last known state. With the target illegal the spell doesn't resolve (CR 608.2b),
/// so no damage is dealt; an indestructible creature is still "destroyed" as far as the damage goes (the ruling).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = destroy_target(g, item, 0) else { return Ok(()) };
    g.end_sentence();
    g.damage(item.object, Target::Player(g.controller(creature)), 2);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], effect),
    ..oracle::CONSIGN_TO_THE_PIT
};

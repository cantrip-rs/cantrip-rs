use cantrip_api::*;
use cantrip_mechanics::{sacrifice_one_of, storm, targets};
use cantrip_oracle as oracle;

/// "Target player sacrifices an attacking creature of their choice" (CR 701.21a): the player chooses among the attacking
/// creatures they control, and a single one is taken without asking; nothing if they have no attacker or the target is gone.
fn sacrifice_an_attacker(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = targets::player(g, item, 0) else { return Ok(()) };
    let attacking: Vec<ObjectId> = g.permanents_of(player).into_iter().filter(|&id| g.is_attacking(id)).collect();
    sacrifice_one_of(g, player, item.object, 1, attacking)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::PLAYER], sacrifice_an_attacker),
    abilities: &[storm::trigger("Storm (When you cast this spell, copy it for each spell cast before it this turn. You may choose new targets for the copies.)")],
    ..oracle::WING_SHARDS
};

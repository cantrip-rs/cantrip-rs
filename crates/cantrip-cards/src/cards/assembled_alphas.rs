use cantrip_api::*;
use cantrip_mechanics::triggers;
use cantrip_oracle as oracle;

/// "This creature deals 3 damage to that creature and 3 damage to that creature's controller" (CR 120.3): one instruction, so both are
/// dealt at once (CR 608.2c). The creature is dealt none if it has left (CR 400.7); whoever controls it, or last did, is dealt theirs
/// either way (CR 608.2h).
fn damage_creature_and_its_controller(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = item.subject.object() else { return Ok(()) };
    let controller = g.controller(creature);
    g.damage_together(&[(item.object, item.subject, 3), (item.object, Target::Player(controller), 3)]);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::BLOCKS, triggers::blocks_or_becomes_blocked),
        damage_creature_and_its_controller,
        "Whenever this creature blocks or becomes blocked by a creature, this creature deals 3 damage to that creature and 3 damage to that creature's controller.",
    )],
    ..oracle::ASSEMBLED_ALPHAS
};

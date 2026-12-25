use cantrip_api::*;
use cantrip_mechanics::{combat, triggers};
use cantrip_oracle as oracle;

/// "That creature's controller draws a card" (CR 121.1): its controller as this resolves, or its last one if it has left.
fn that_creatures_controller_draws_a_card(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = item.subject.object() else { return Ok(()) };
    let controller = g.controller(creature);
    g.draw(controller, 1);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    block_requirements: &[combat::all_creatures_able_to_block_this_do_so],
    abilities: &[triggered(
        when_asked(EventMask::BLOCKS, triggers::becomes_blocked_by_a_creature),
        that_creatures_controller_draws_a_card,
        "Whenever this creature becomes blocked by a creature, that creature's controller draws a card.",
    )],
    ..oracle::NESSIAN_BOAR
};

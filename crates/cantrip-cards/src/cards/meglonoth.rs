use cantrip_api::*;
use cantrip_mechanics::{targets, triggers};
use cantrip_oracle as oracle;

/// "Whenever this creature blocks a creature, this creature deals damage to that creature's controller equal to this creature's
/// power" (CR 509.1). One trigger for each creature it blocks (the `Blocks` event of each attacker), about that attacker.
/// The damage is dealt to the controller the attacker has as this resolves, or its last one if it has left (CR 608.2h). The
/// power is Meglonoth's as it last existed on the battlefield if it has left (CR 608.2h); a power of 0 or less deals
/// nothing (CR 107.1b, 120.8).
fn deal_damage_to_attackers_controller(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = item.subject.object() else { return Ok(()) };
    let power = targets::power_or_last_known(g, item.object).max(0) as u32;
    let controller = g.controller(creature);
    g.damage(item.object, Target::Player(controller), power);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::BLOCKS, triggers::this_blocks_a_creature),
        deal_damage_to_attackers_controller,
        "Whenever this creature blocks a creature, this creature deals damage to that creature's controller equal to this creature's power.",
    )],
    ..oracle::MEGLONOTH
};

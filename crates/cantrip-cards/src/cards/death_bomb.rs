use cantrip_api::*;
use cantrip_mechanics::{destroy_target_no_regen, targets};
use cantrip_oracle as oracle;

/// "Destroy target nonblack creature. It can't be regenerated. Its controller loses 2 life" (CR 701.19c, 119.3). The controller is
/// read as the creature last existed, once it has been destroyed (CR 608.2h).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = destroy_target_no_regen(g, item, 0) else { return Ok(()) };
    let its_controller = g.controller(creature);
    g.lose_life(its_controller, 2);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::NONBLACK_CREATURE], effect),
    // As an additional cost to cast this spell, sacrifice a creature (CR 118.8).
    additional_cost: Some(Cost::sacrifice(1, targets::filters::creature)),
    ..oracle::DEATH_BOMB
};

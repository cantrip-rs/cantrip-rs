use cantrip_api::*;
use cantrip_mechanics::{destroy_target, targets};
use cantrip_oracle as oracle;

/// "Destroy target creature. Its controller loses 2 life." (CR 608.2h): the controller is read from the creature as it was
/// destroyed, its last known state.
fn destroy_and_lose_two(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = destroy_target(g, item, 0) else { return Ok(()) };
    g.end_sentence();
    g.lose_life(g.controller(creature), 2);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], destroy_and_lose_two),
    // "As an additional cost to cast this spell, sacrifice a creature" (CR 118.8).
    additional_cost: Some(Cost::sacrifice(1, targets::filters::creature)),
    ..oracle::LAUNCH_PARTY
};

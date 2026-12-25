use cantrip_api::*;
use cantrip_mechanics::{library, pump, targets};
use cantrip_oracle as oracle;

/// "Target creature gets +3/+3 until end of turn. It gets an additional +2/+2 until end of turn for each card named Growth Cycle in
/// your graveyard." (CR 611.2a): the cards are counted as the spell resolves (CR 608.2h), when this spell is on the stack and not yet
/// in the graveyard, so both sentences are one change of the creature. Nothing if the target is no longer legal (CR 608.2b).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    let cycles = g.state().graveyard_cards(item.controller).filter(|&id| library::object_names(g, id).contains(&"Growth Cycle")).count() as i32;
    pump(g, item.object, creature, 3 + 2 * cycles, 3 + 2 * cycles);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::CREATURE], effect), ..oracle::GROWTH_CYCLE };

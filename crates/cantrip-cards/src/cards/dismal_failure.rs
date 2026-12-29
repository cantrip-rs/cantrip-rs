use cantrip_api::*;
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

/// "Counter target spell. Its controller discards a card." (CR 701.9a): the countered spell's controller chooses a card of their
/// hand to discard, and only while the spell was a legal target as this resolves.
fn counter_then_its_controller_discards(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(spell) = targets::object(g, item, 0) else { return Ok(()) };
    let its_controller = g.controller(spell);
    g.counter(spell);
    g.end_sentence();
    cantrip_mechanics::discard_chosen(g, its_controller, item.object, 1)?;
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::SPELL], counter_then_its_controller_discards), ..oracle::DISMAL_FAILURE };

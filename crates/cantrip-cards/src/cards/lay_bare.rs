use cantrip_api::*;
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

/// "Counter target spell. Look at its controller's hand." (CR 608.2c, 608.2h, 701.6): the player who controlled the spell on the
/// stack shows you the hand they have once the spell has been countered, and does so even if it can't be. Nothing is looked at if
/// the target is no longer legal (CR 608.2b).
fn counter_and_look_at_its_controllers_hand(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(spell) = targets::object(g, item, 0) else { return Ok(()) };
    let its_controller = g.controller(spell);
    g.counter(spell);
    g.end_sentence();
    let hand = g.state().zone(Zone::hand(its_controller)).to_vec();
    g.look_at(item.controller, &hand);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::SPELL], counter_and_look_at_its_controllers_hand), ..oracle::LAY_BARE };

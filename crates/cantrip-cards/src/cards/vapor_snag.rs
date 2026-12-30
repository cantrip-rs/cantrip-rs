use cantrip_api::*;
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

/// "Return target creature to its owner's hand. Its controller loses 1 life." (CR 400.3, 119.3): its controller as it last existed on
/// the battlefield (CR 608.2h), read before it leaves, who need not be its owner.
fn return_it_then_its_controller_loses_1_life(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    let controller = g.controller(creature);
    g.return_to_hand(&[creature]);
    g.end_sentence();
    g.lose_life(controller, 1);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::CREATURE], return_it_then_its_controller_loses_1_life), ..oracle::VAPOR_SNAG };

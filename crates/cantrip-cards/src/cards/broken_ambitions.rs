use cantrip_api::*;
use cantrip_mechanics::{clash, targets};
use cantrip_oracle as oracle;

/// "Counter target spell unless its controller pays {X}. Clash with an opponent. If you win, that spell's controller mills four
/// cards." (CR 701.6, 701.30, 701.17): the clash comes whether or not {X} was paid. The player who mills is the one who
/// controlled the spell on the stack, not the player clashed with.
fn counter_and_clash(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(target) = targets::object(g, item, 0) else { return Ok(()) };
    let controller = g.controller(target);
    cantrip_mechanics::counter_unless_pays_x(g, item, 0, item.x as u32)?;
    if clash::with_an_opponent(g, item)?.won {
        g.mill(controller, 4);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::SPELL], counter_and_clash), ..oracle::BROKEN_AMBITIONS };

use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

const VEX_DRAW: Question = Question::new("Draw", "draw a card?", "", "Draw", "Don't draw");

/// "Counter target spell. That spell's controller may draw a card." (CR 701.6, 121.3): the countered spell's controller decides
/// whether to draw, and only while the spell was a legal target as this resolves.
fn counter_then_its_controller_may_draw(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(spell) = targets::object(g, item, 0) else { return Ok(()) };
    let its_controller = g.controller(spell);
    g.counter(spell);
    g.end_sentence();
    effects::may_draw(g, its_controller, item.object, 1, &VEX_DRAW)?;
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::SPELL], counter_then_its_controller_may_draw), ..oracle::VEX };

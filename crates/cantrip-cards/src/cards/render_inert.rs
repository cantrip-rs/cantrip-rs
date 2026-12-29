use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Remove up to five counters from target permanent. Draw a card." An illegal target makes the spell do nothing (CR 608.2b),
/// so the card is not drawn then.
fn remove_five_counters_then_draw(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(permanent) = targets::object(g, item, 0) else { return Ok(()) };
    g.remove_counters_up_to(item.controller, item.object, permanent, 5)?;
    g.end_sentence();
    effects::draw(g, item, 1)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::PERMANENT], remove_five_counters_then_draw),
    ..oracle::RENDER_INERT
};

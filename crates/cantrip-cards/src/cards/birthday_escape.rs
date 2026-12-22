use cantrip_api::*;
use cantrip_mechanics::{effects, the_ring};
use cantrip_oracle as oracle;

/// "Draw a card. The Ring tempts you." (CR 121.1, 701.54): the draw comes first, then the Ring tempts you, choosing a creature
/// you control if you have one (ruling: the Ring can tempt you even with no creature).
fn draw_a_card_then_the_ring_tempts_you(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::draw(g, item, 1)?;
    the_ring::the_ring_tempts_you(g, item)
}

pub static CARD: CardDef = CardDef { spell: spell(&[], draw_a_card_then_the_ring_tempts_you), ..oracle::BIRTHDAY_ESCAPE };

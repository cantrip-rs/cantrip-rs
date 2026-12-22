use cantrip_api::*;
use cantrip_mechanics::{discard_at_random, effects};
use cantrip_oracle as oracle;

/// "Discard your hand. Draw seven cards, then discard three cards at random." The hand leaves first; the seven are drawn (fewer
/// if the library runs short, which loses the game later); three of the cards you then hold are picked at random and discarded.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::discard_hand_then_draw(g, item, 7)?;
    discard_at_random(g, item.controller, 3);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], effect), ..oracle::DRASTIC_REVELATION };

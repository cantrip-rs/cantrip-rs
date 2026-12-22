use cantrip_api::*;
use cantrip_mechanics::history;
use cantrip_oracle as oracle;

/// "Discard your hand, then draw a card for each card you've discarded this turn." The count is taken after the discard, so it
/// includes the cards of this hand and any discarded earlier this turn (whatever discarded them).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.discard_hand(item.controller);
    let drawn = history::cards_discarded_this_turn(g, item.controller);
    g.draw(item.controller, drawn);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], effect), ..oracle::CHANGE_OF_FORTUNE };

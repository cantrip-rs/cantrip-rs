use cantrip_api::*;
use cantrip_mechanics::{library, targets};
use cantrip_oracle as oracle;

/// "Mill five cards. You may put a permanent card from among the cards milled this way into your hand." (CR 701.17a, 608.2d):
/// the choice is offered only among the cards milled, and only if one of them is a permanent card.
fn mill_five_then_may_take_a_permanent_card(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    library::mill_then_may_take_into_hand(g, item.controller, item.object, 5, "permanent", targets::is_permanent_card)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], mill_five_then_may_take_a_permanent_card),
    ..oracle::WASTEFUL_HARVEST
};

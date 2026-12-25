use cantrip_api::*;
use cantrip_mechanics::{library, select, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "You may return a permanent card from your graveyard to your hand" (CR 110.4a): a permanent card, one at most, chosen from the
/// graveyard as the mill left it.
const PERMANENT_CARD: select::Selection = select::Selection::of(select::up_to(1), &[select::PERMANENT_CARD]).called("permanent");

/// "Mill two cards, then you may return a permanent card from your graveyard to your hand" (CR 701.17a, 608.2c): a card just milled
/// is one the choice may take, and the player may choose none.
fn mill_two_then_return_a_permanent_card(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    library::mill_then_return_a_card(g, item, 2, PERMANENT_CARD)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        mill_two_then_return_a_permanent_card,
        "When this creature enters, mill two cards, then you may return a permanent card from your graveyard to your hand.",
    )],
    ..oracle::ACOLYTE_OF_AFFLICTION
};

use cantrip_api::*;
use cantrip_mechanics::{discard_chosen, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "When this creature enters, discard a card" (CR 701.9): the discard is not optional, and with an empty hand nothing is
/// discarded.
fn discard_a_card(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    discard_chosen(g, item.controller, item.object, 1)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(THIS_ENTERS, discard_a_card, "When this creature enters, discard a card.")],
    ..oracle::PALE_RIDER_OF_TROSTAD
};

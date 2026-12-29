use cantrip_api::*;
use cantrip_mechanics::{cards_in_hand, counter_unless_pays, targets};
use cantrip_oracle as oracle;

/// "Counter target spell unless its controller pays {1} for each card in your hand." (CR 118.12a): counted as this resolves, when this
/// card is on the stack and not in the hand (CR 601.2a); the payment is asked even when it is {0} (CR 118.5).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let cards = cards_in_hand(g, item.controller) as u32;
    counter_unless_pays(g, item, 0, generic(cards))?;
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::SPELL], effect), ..oracle::OPPRESSIVE_WILL };

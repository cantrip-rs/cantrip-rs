use cantrip_api::*;
use cantrip_mechanics::{cards_in_hand, effects, triggers};
use cantrip_oracle as oracle;

/// "When this creature enters, sacrifice it unless you pay {1} for each card in your hand." (CR 608.2c, 118.12, 701.21a):
/// the count is the hand as the trigger resolves, so the payment is built then; declining or paying short sacrifices it.
fn pay_one_for_each_card_in_hand(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let hand = cards_in_hand(g, item.controller) as u32;
    effects::sacrifice_this_unless_pay(g, item, Cost::mana(ManaCost { generic: hand, ..ManaCost::ZERO }))
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        pay_one_for_each_card_in_hand,
        "When this creature enters, sacrifice it unless you pay {1} for each card in your hand.",
    )],
    ..oracle::MEGATHERIUM
};

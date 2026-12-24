use cantrip_api::*;
use cantrip_mechanics::triggers;
use cantrip_oracle as oracle;

const PAY_TO_DRAIN: Question =
    Question::new("PayDrain", "pay {cost} to have each opponent lose 2 life and you gain 2 life?", "", "Pay {cost}", "Don't pay");

/// "You may pay {1}. If you do, each opponent loses 2 life and you gain 2 life" (CR 118.12, 119.3): every opponent
/// loses 2 together, and the gain does not depend on what they lost.
fn may_pay_one_each_opponent_loses_2_life(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if g.may_pay(g.item_asker(item, item.controller), item.object, Cost::mana(generic(1)), &PAY_TO_DRAIN)? {
        g.each_opponent_loses_life(item.controller, 2);
        g.gain_life(item.controller, 2);
    }
    Ok(())
}

/// Enchantment: "Whenever you cycle or discard a card" (`triggers::YOU_DISCARD`): cycling discards the card (CR 702.29a), so one
/// trigger per cycle and per discard, and the cycle is not a second event (the ruling: a cycle triggers this once).
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOU_DISCARD,
        may_pay_one_each_opponent_loses_2_life,
        "Whenever you cycle or discard a card, you may pay {1}. If you do, each opponent loses 2 life and you gain 2 life.",
    )],
    ..oracle::FAITH_OF_THE_DEVOTED
};

use cantrip_api::*;
use cantrip_mechanics::triggers::{THIS_ENTERS, THIS_LEAVES};
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "When this creature enters, put a +1/+1 counter on it for each card in your hand. If you do, discard your hand" (CR 122.1, 608.2c,
/// 701.9): the count is the hand as the ability resolves. The hand goes only if a counter really was put on it: none is when it has
/// left the battlefield (the ruling), when the hand is empty or when a replacement keeps them off (CR 614.1a).
fn counter_for_each_card_in_hand_then_discard(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let cards = g.state().zone(Zone::hand(item.controller)).len() as i32;
    let before = g.state().obj(item.object).counters(CounterKind::PlusOne);
    g.add_counters(item.object, CounterKind::PlusOne, cards);
    if g.state().obj(item.object).counters(CounterKind::PlusOne) > before {
        g.discard_hand(item.controller);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(THIS_ENTERS, counter_for_each_card_in_hand_then_discard, "When this creature enters, put a +1/+1 counter on it for each card in your hand. If you do, discard your hand."),
        triggered(THIS_LEAVES, effects::draw_a_card_for_each_plus_one_counter_on_this, "When this creature leaves the battlefield, draw a card for each +1/+1 counter on it."),
    ],
    ..oracle::THOUGHT_GORGER
};

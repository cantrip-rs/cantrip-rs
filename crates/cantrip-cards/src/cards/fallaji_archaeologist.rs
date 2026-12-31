use cantrip_api::*;
use cantrip_mechanics::{library, triggers};
use cantrip_oracle as oracle;

/// "When this creature enters, mill three cards. You may put a noncreature, nonland card from among the cards milled this way into
/// your hand. If you don't, put a +1/+1 counter on this creature." (CR 701.17a, 701.17c, 608.2c): the cards as they are where they
/// went. Nothing taken, or nothing to take, and the counter goes on (nowhere, if the creature has left, CR 400.7).
fn mill_then_take_or_grow(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let taken = library::mill_then_may_take_into_hand(g, item.controller, item.object, 3, "noncreature, nonland", |card| {
        !card.is(CardType::Creature) && !card.is(CardType::Land)
    })?;
    if taken.is_empty() {
        g.add_counters(item.object, CounterKind::PlusOne, 1);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        mill_then_take_or_grow,
        "When this creature enters, mill three cards. You may put a noncreature, nonland card from among the cards milled this way into your hand. If you don't, put a +1/+1 counter on this creature. (To mill a card, put the top card of your library into your graveyard.)",
    )],
    ..oracle::FALLAJI_ARCHAEOLOGIST
};

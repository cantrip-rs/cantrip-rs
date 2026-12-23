use cantrip_api::*;
use cantrip_mechanics::{cards_at_random_from_hand, hand, library, triggers};
use cantrip_oracle as oracle;

/// "When this creature enters, draw three cards, then discard two cards at random. If two cards that share a card type are
/// discarded this way, put two +1/+1 counters on this creature" (CR 121.1, 701.9b, 205.2a, 122.1): both cards leave together, and
/// each is what it was where the discard put it (`hand::discarded_chars`; one in a hidden zone unrevealed has no type, CR 701.9c).
fn draw_three_then_discard_two_at_random(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.draw(item.controller, 3);
    let cards = cards_at_random_from_hand(g, item.controller, 2);
    let gone = g.discard_at_random(&cards, false);
    let share_a_type = |a: ObjectId, b: ObjectId| match (hand::discarded_chars(&*g, a), hand::discarded_chars(&*g, b)) {
        (Some(a), Some(b)) => CardType::ALL.into_iter().any(|t| a.is(t) && b.is(t)),
        _ => false,
    };
    if library::two_milled_cards_share(&gone, share_a_type) {
        g.add_counters(item.object, CounterKind::PlusOne, 2);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(triggers::THIS_ENTERS, draw_three_then_discard_two_at_random, "When this creature enters, draw three cards, then discard two cards at random. If two cards that share a card type are discarded this way, put two +1/+1 counters on this creature.")],
    ..oracle::ROWDY_CREW
};

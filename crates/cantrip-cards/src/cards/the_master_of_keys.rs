use cantrip_api::*;
use cantrip_mechanics::{escape, triggers};
use cantrip_oracle as oracle;

/// "Put X +1/+1 counters on it and mill twice X cards." (CR 107.3m, 701.17a): the X it was cast with, none if it wasn't, and still read,
/// the cards milled all the same, if it has left (the ruling).
fn counters_and_mill(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let x = u32::from(g.obj(item.object).x);
    g.add_counters(item.object, CounterKind::PlusOne, x as i32);
    g.mill(item.controller, 2 * x);
    Ok(())
}

/// "Each enchantment card in your graveyard has escape. The escape cost is equal to the card's mana cost plus exile three other cards from
/// your graveyard." (CR 702.138a, 113.6): judged as the spell it would be cast as (CR 601.3e, 709.3a), so a half that is an enchantment
/// escapes for that half's cost. One with no mana cost can't be paid for (CR 118.6).
fn escape_cost(q: &dyn Query, asker: &Asker, card: ObjectId, caster: PlayerId) -> Option<Cost> {
    if caster != asker.controller || q.obj(card).owner != asker.controller {
        return None;
    }
    let c = q.chars(card);
    let def = q.card(c.card);
    (c.is(CardType::Enchantment) && def.has_cost).then(|| escape::cost(def.cost, 3))
}

// Flying is the core's, read from the card's JSON.
pub static CARD: CardDef = CardDef {
    granted_ways: &[escape::granted(escape_cost)],
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        counters_and_mill,
        "When The Master of Keys enters, put X +1/+1 counters on it and mill twice X cards.",
    )],
    ..oracle::THE_MASTER_OF_KEYS
};

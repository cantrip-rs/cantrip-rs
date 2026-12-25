use cantrip_api::*;
use cantrip_mechanics::{targets, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "When this creature enters, counter target spell. Put X +1/+1 counters on this creature, where X is that spell's mana value."
/// (CR 603.6a, 701.6a, 122.1, 202.3): the mana value is read before the spell is countered, and the counters go on even when the
/// spell can't be countered. Nothing happens if the spell is no longer a legal target (CR 608.2b).
fn counter_and_grow(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(spell) = targets::object(g, item, 0) else { return Ok(()) };
    let x = g.mana_value(spell) as i32;
    g.counter(spell);
    g.add_counters(item.object, CounterKind::PlusOne, x);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(THIS_ENTERS, counter_and_grow, "When this creature enters, counter target spell. Put X +1/+1 counters on this creature, where X is that spell's mana value.")
        .targets(&[targets::SPELL])],
    ..oracle::DRAINING_WHELK
};

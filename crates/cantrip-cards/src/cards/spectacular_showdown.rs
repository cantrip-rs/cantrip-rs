use cantrip_api::*;
use cantrip_mechanics::{counters, goad, overload, targets};
use cantrip_oracle as oracle;

/// "Put a double strike counter on target creature, then goad each creature that had a double strike counter put on it this way."
/// (CR 122.1b, 701.15a): overloaded (CR 702.96a), "each creature" is every creature on the battlefield, the controller's own too.
fn double_strike_counter_then_goad(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let creatures = overload::affected(g, item, |chars, _| chars.is(CardType::Creature));
    let puts: Vec<_> = creatures.into_iter().map(|creature| (item.controller, creature, CounterKind::DoubleStrike, 1)).collect();
    let countered = counters::put_and_say_on_which(g, &puts);
    goad::goad_each(g, item, &countered);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], double_strike_counter_then_goad),
    overload: Some(mana("{4}{R}{R}{R}")),
    ..oracle::SPECTACULAR_SHOWDOWN
};

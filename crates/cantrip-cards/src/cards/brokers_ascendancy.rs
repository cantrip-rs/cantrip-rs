use cantrip_api::*;
use cantrip_mechanics::triggers::YOUR_END_STEP;
use cantrip_oracle as oracle;

/// "Put a +1/+1 counter on each creature you control and a loyalty counter on each planeswalker you control": one putting of
/// counters (CR 122.1, 122.6, 603.2c), on what its controller controls as it resolves. A permanent that is both a creature and
/// a planeswalker then gets both counters (ruling 2022-04-29), each kind read through the layers.
fn counters_on_creatures_and_planeswalkers(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let mut puts: Vec<(ObjectId, CounterKind, i32)> = Vec::new();
    for id in g.permanents_of(item.controller) {
        let chars = g.chars(id);
        if chars.is(CardType::Creature) {
            puts.push((id, CounterKind::PlusOne, 1));
        }
        if chars.is(CardType::Planeswalker) {
            puts.push((id, CounterKind::Loyalty, 1));
        }
    }
    g.add_counters_together(&puts);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        YOUR_END_STEP,
        counters_on_creatures_and_planeswalkers,
        "At the beginning of your end step, put a +1/+1 counter on each creature you control and a loyalty counter on each planeswalker you control.",
    )],
    ..oracle::BROKERS_ASCENDANCY
};

use cantrip_api::*;
use cantrip_mechanics::{history, suspend, triggers};
use cantrip_oracle as oracle;

/// "This creature enters with three +1/+1 counters on it if you didn't cast it from your hand" (CR 614.1c, 122.1): read off the
/// history of its cast (`history::you_cast_it_from_your_hand`), so a card cast from hand enters with none, and one put onto the
/// battlefield or cast from anywhere else enters with three. One countered after a cast from hand and then returned from the
/// graveyard is a new object, which was not cast (CR 400.7).
fn enters_with_counters_unless_cast_from_your_hand(g: &mut dyn Game, entering: &mut Entering) -> Result<(), Suspend> {
    if !history::you_cast_it_from_your_hand(g, entering.object, entering.controller) {
        entering.counters[CounterKind::PlusOne as usize] += 3;
    }
    Ok(())
}

/// "When this creature dies, exile it with three time counters on it and it gains suspend" (CR 702.62a, 400.7e, 603.10a): the
/// card it became in the graveyard, if it is still there, is exiled with three time counters, and if it doesn't have suspend it
/// gains it (`suspend::gains_suspend_if_it_lacks_it`). A card taken from the graveyard first has nothing to exile.
fn exile_with_three_time_counters_and_suspend(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let it = g.found_all_after_move(item.object);
    for card in suspend::exile_all_with_time_counters(g, &it, 3) {
        suspend::gains_suspend_if_it_lacks_it(g, item.object, card);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    enters: Some(enters_with_counters_unless_cast_from_your_hand),
    abilities: &[triggered(
        triggers::THIS_DIES,
        exile_with_three_time_counters_and_suspend,
        "When this creature dies, exile it with three time counters on it and it gains suspend.",
    )],
    ..oracle::EPOCHRASITE
};

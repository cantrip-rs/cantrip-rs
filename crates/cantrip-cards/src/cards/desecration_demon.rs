use cantrip_api::*;
use cantrip_mechanics::{players, targets, triggers};
use cantrip_oracle as oracle;

/// "Any opponent may sacrifice a creature of their choice. If a player does, tap this creature and put a +1/+1 counter on it"
/// (CR 701.21a, 608.2c-d): the creature is tapped and gets one counter if any opponent sacrificed - one, however many creatures
/// were sacrificed (the rulings). A Demon that has left the battlefield is not tapped and gets nothing.
fn opponents_may_sacrifice_to_tap_and_grow(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let sacrificed = players::any_opponent_may_sacrifice_a_creature(g, item)?;
    g.end_sentence();
    if sacrificed && targets::permanent(g, item.object) {
        g.tap(item.object);
        g.add_counters(item.object, CounterKind::PlusOne, 1);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::EACH_PLAYERS_BEGINNING_OF_COMBAT,
        opponents_may_sacrifice_to_tap_and_grow,
        "At the beginning of each combat, any opponent may sacrifice a creature of their choice. If a player does, tap this creature and put a +1/+1 counter on it.",
    )],
    ..oracle::DESECRATION_DEMON
};

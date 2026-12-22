use cantrip_api::*;
use cantrip_mechanics::{effects, parley, triggers};
use cantrip_oracle as oracle;

/// "Each player reveals the top card of their library. For each nonland card revealed this way, put a +1/+1 counter on this
/// creature. Then each player draws a card."
fn parley_counters(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let nonland = parley::reveal_counting_nonland(g);
    g.add_counters(item.object, CounterKind::PlusOne, nonland as i32);
    effects::each_player_draws_a_card(g, item)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        parley_counters,
        "Parley — When this creature enters, each player reveals the top card of their library. For each nonland card revealed this way, put a +1/+1 counter on this creature. Then each player draws a card.",
    )],
    ..oracle::SELVALAS_ENFORCER
};

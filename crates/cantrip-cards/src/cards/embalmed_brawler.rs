use cantrip_api::*;
use cantrip_mechanics::{amplify, triggers::THIS_ATTACKS_OR_BLOCKS};
use cantrip_oracle as oracle;

/// "You lose 1 life for each +1/+1 counter on it" (CR 119.3): one loss of that much life, the counters counted as the ability resolves,
/// or as the Brawler last was on the battlefield if it has left (CR 113.7a, 608.2h).
fn lose_life_for_each_counter(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.lose_life(item.controller, g.obj(item.object).counters(CounterKind::PlusOne));
    Ok(())
}

pub static CARD: CardDef = CardDef {
    enters: Some(amplify::enters::<1>),
    abilities: &[triggered(
        THIS_ATTACKS_OR_BLOCKS,
        lose_life_for_each_counter,
        "Whenever this creature attacks or blocks, you lose 1 life for each +1/+1 counter on it.",
    )],
    ..oracle::EMBALMED_BRAWLER
};

use cantrip_api::*;
use cantrip_mechanics::{exchange, targets, triggers};
use cantrip_oracle as oracle;

/// "Exchange its power and the power of target creature it's blocking until end of combat" (CR 701.12a, 608.2b).
fn exchange_powers(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(attacker) = targets::object(g, item, 0) {
        exchange::powers(g, item.object, item.object, attacker, Duration::EndOfCombat);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_BLOCKS,
        exchange_powers,
        "Whenever this creature blocks, exchange its power and the power of target creature it's blocking until end of combat.",
    )
    .targets(&[targets::CREATURE_IT_IS_BLOCKING])],
    ..oracle::SERENE_MASTER
};

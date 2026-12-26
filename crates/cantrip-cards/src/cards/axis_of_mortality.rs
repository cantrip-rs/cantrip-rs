use cantrip_api::*;
use cantrip_mechanics::{effects, exchange, targets, triggers};
use cantrip_oracle as oracle;

const ASK: Question = Question::new("Exchange", "exchange life totals?", "", "Exchange", "Don't exchange").no_default();

/// "At the beginning of your upkeep, you may have two target players exchange life totals." (CR 603.2, 701.12c, 119.3). The two
/// players were chosen when the trigger went on the stack; you are asked as it resolves, and if either is no longer legal there is
/// no exchange (CR 608.2b). One that can't be completed is not offered (CR 608.2d, 701.12a).
fn upkeep_may_exchange_life(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let (Some(a), Some(b)) = (targets::player(g, item, 0), targets::player(g, item, 1)) else { return Ok(()) };
    if !exchange::could_exchange_life_totals(g, a, b) || !effects::ask_may(g, item.controller, item.object, Purpose::Ask(&ASK))? {
        return Ok(());
    }
    exchange::life_totals(g, a, b);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOUR_UPKEEP,
        upkeep_may_exchange_life,
        "At the beginning of your upkeep, you may have two target players exchange life totals.",
    )
    .targets(&[targets::PLAYER.between(2, 2)])],
    ..oracle::AXIS_OF_MORTALITY
};

use cantrip_api::*;
use cantrip_mechanics::{history, triggers};
use cantrip_oracle as oracle;

/// "Each opponent loses 3 life." (CR 119.3)
fn each_opponent_loses_3(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.each_opponent_loses_life(item.controller, 3);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    // "At the beginning of your end step, if you gained 3 or more life this turn, ..." (CR 603.4, 119.3): checked as the step
    // begins and again as it resolves.
    abilities: &[triggered(
        triggers::YOUR_END_STEP,
        each_opponent_loses_3,
        "At the beginning of your end step, if you gained 3 or more life this turn, each opponent loses 3 life.",
    )
    .condition(history::you_gained_three_or_more_life_this_turn)],
    ..oracle::INDULGING_PATRICIAN
};

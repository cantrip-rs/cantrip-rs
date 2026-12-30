use cantrip_api::*;
use cantrip_mechanics::commander;
use cantrip_mechanics::triggers::BEGINNING_OF_YOUR_COMBAT;
use cantrip_oracle as oracle;

/// "Each opponent loses 3 life" (CR 119.3): every opponent still in the game loses it together.
fn each_opponent_loses_3_life(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.each_opponent_loses_life(item.controller, 3);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        BEGINNING_OF_YOUR_COMBAT,
        each_opponent_loses_3_life,
        "Lieutenant \u{2014} At the beginning of combat on your turn, if you control your commander, each opponent loses 3 life.",
    )
    // The lieutenant's intervening "if" (CR 603.4, 207.2c): asked as combat begins and again as the ability resolves.
    .condition(commander::you_control_your_commander)],
    ..oracle::LOYAL_SUBORDINATE
};

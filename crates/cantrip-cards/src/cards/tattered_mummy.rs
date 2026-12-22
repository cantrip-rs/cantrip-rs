use cantrip_api::*;
use cantrip_mechanics::triggers;
use cantrip_oracle as oracle;

/// "Each opponent loses 2 life." (CR 119.3): every opponent still in the game loses it together.
fn each_opponent_loses_2_life(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.each_opponent_loses_life(item.controller, 2);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::THIS_DIES, each_opponent_loses_2_life, "When this creature dies, each opponent loses 2 life."),
    ],
    ..oracle::TATTERED_MUMMY
};

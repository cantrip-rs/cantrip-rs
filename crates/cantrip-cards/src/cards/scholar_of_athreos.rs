use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Each opponent loses 1 life. You gain life equal to the life lost this way." (CR 119.3, 608.2c): every opponent loses the life
/// together, and the controller gains only what was actually lost in total.
fn each_opponent_loses_1_you_gain_life_lost(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::each_opponent_loses_life_you_gain_life_lost(g, item.controller, 1);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{2}{B}"), each_opponent_loses_1_you_gain_life_lost, "{2}{B}: Each opponent loses 1 life. You gain life equal to the life lost this way.")],
    ..oracle::SCHOLAR_OF_ATHREOS
};

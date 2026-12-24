use cantrip_api::*;
use cantrip_mechanics::{effects, triggers::YOUR_UPKEEP};
use cantrip_oracle as oracle;

/// "At the beginning of your upkeep, each opponent loses 1 life. You gain life equal to the life lost this way" (CR
/// 119.3): the drain of `effects::each_opponent_loses_life_you_gain_life_lost`, which gains the life actually lost (none
/// when an opponent loses nothing), once per your upkeep.
fn each_opponent_loses_1_life_and_you_gain_the_life_lost(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::each_opponent_loses_life_you_gain_life_lost(g, item.controller, 1);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        YOUR_UPKEEP,
        each_opponent_loses_1_life_and_you_gain_the_life_lost,
        "At the beginning of your upkeep, each opponent loses 1 life. You gain life equal to the life lost this way.",
    )],
    ..oracle::SUBVERSION
};

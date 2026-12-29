use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Each opponent loses 3 life. You gain life equal to the life lost this way." (CR 119.3, 608.2c)
fn tithe(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::each_opponent_loses_life_you_gain_life_lost(g, item.controller, 3);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], tithe), ..oracle::BLOOD_TITHE };

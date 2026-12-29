use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Each opponent loses two times X life. You gain life equal to the life lost this way." (CR 107.3a, 119.3): the gain is the life
/// all the opponents really lost, added up.
fn drain_twice_x(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::each_opponent_loses_life_you_gain_life_lost(g, item.controller, 2 * item.x as i32);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], drain_twice_x), ..oracle::DEBT_TO_THE_DEATHLESS };

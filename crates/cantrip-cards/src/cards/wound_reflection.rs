use cantrip_api::*;
use cantrip_mechanics::{effects, triggers::EACH_END_STEP};
use cantrip_oracle as oracle;

/// "At the beginning of each end step, each opponent loses life equal to the life they lost this turn" (CR 119.3, 603.2b, 608.2h):
/// the shared `effects::each_opponent_loses_life_lost_this_turn`, which reads each opponent's life lost this turn when the ability resolves,
/// so life lost later in the turn is not counted and each Wound Reflection counts separately (the card's rulings).
fn each_opponent_loses_again(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::each_opponent_loses_life_lost_this_turn(g, item.controller);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        EACH_END_STEP,
        each_opponent_loses_again,
        "At the beginning of each end step, each opponent loses life equal to the life they lost this turn. (Damage causes loss of life.)",
    )],
    ..oracle::WOUND_REFLECTION
};

use cantrip_api::*;
use cantrip_mechanics::{effects, history, triggers};
use cantrip_oracle as oracle;

/// It That Rides as One, the back face: first strike, trample and lifelink, as printed.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::EACH_END_STEP,
        effects::transform_self,
        "At the beginning of the end step, if you gained 3 or more life this turn, transform this creature.",
    )
    .condition(history::you_gained_three_or_more_life_this_turn)],
    ..oracle::LONE_RIDER
};

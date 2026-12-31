use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "Whenever one or more other creatures you control die" (CR 700.4, 603.2c, 603.10a): the other creatures are judged as they last
/// were on the battlefield, and those that die together are one batch. "This ability triggers only once each turn" (CR 603.2h) is
/// `triggers_each_turn(1)`, so a second death later in the same turn triggers nothing. Each opponent loses 2 life and you gain 2 life
/// (CR 119.3); Etched Familiar and Siege Rhino print the same shape of life loss.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::ANOTHER_CREATURE_YOU_CONTROL_DIES,
        effects::each_opponent_loses_life_you_gain_life::<2>,
        "Whenever one or more other creatures you control die, each opponent loses 2 life and you gain 2 life. This ability triggers only once each turn.",
    )
    .once_per_batch()
    .triggers_each_turn(1)],
    ..oracle::VRAAN_EXECUTIONER_THANE
};

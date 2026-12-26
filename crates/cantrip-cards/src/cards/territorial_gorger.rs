use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "Whenever you get one or more {E} (energy counters), this creature gets +2/+2 until end of turn." (CR 107.14, 611.2a): the
/// trigger fires once per event that gives energy, and the pump lasts until the cleanup step.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOU_GET_ENERGY,
        effects::this_gets::<2, 2>,
        "Whenever you get one or more {E} (energy counters), this creature gets +2/+2 until end of turn.",
    )],
    ..oracle::TERRITORIAL_GORGER
};

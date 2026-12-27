use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "When this creature enters, creatures your team controls get +1/+1 until end of turn" (CR 611.2c): the creatures controlled as the
/// ability resolves, this one included. The engine has no team, so "your team" is "you" (CR 102.1).
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        effects::creatures_you_control_get::<1, 1>,
        "When this creature enters, creatures your team controls get +1/+1 until end of turn.",
    )],
    ..oracle::DWARVEN_LIGHTSMITH
};

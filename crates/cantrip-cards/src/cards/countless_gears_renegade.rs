use cantrip_api::*;
use cantrip_mechanics::triggers::THIS_ENTERS;
use cantrip_mechanics::{history, tokens};
use cantrip_oracle as oracle;

/// "Revolt — When this creature enters, if a permanent left the battlefield under your control this turn, create a 1/1
/// colorless Servo artifact creature token." (CR 207.2c, 603.4): the shared revolt condition.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        tokens::create_a_servo,
        "Revolt — When this creature enters, if a permanent left the battlefield under your control this turn, create a 1/1 colorless Servo artifact creature token.",
    )
    .condition(history::disappear)],
    ..oracle::COUNTLESS_GEARS_RENEGADE
};

pub static EXTRA: &[&CardDef] = &[&tokens::SERVO];

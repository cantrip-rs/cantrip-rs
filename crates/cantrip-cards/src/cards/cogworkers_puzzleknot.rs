use cantrip_api::*;
use cantrip_mechanics::{tokens, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::THIS_ENTERS, tokens::create_a_servo, "When this artifact enters, create a 1/1 colorless Servo artifact creature token."),
        ability(
            Cost::mana(mana("{1}{W}")).and(SACRIFICE_THIS),
            tokens::create_a_servo,
            "{1}{W}, Sacrifice this artifact: Create a 1/1 colorless Servo artifact creature token.",
        ),
    ],
    ..oracle::COGWORKERS_PUZZLEKNOT
};

pub static EXTRA: &[&CardDef] = &[&tokens::SERVO];

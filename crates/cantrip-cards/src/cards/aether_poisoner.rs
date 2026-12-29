use cantrip_api::*;
use cantrip_mechanics::{effects, energy, tokens, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::THIS_ENTERS, effects::you_get_energy::<2>, "When this creature enters, you get {E}{E} (two energy counters)."),
        triggered(
            triggers::THIS_ATTACKS,
            energy::may_pay_energy_create_a_servo::<2>,
            "Whenever this creature attacks, you may pay {E}{E}. If you do, create a 1/1 colorless Servo artifact creature token.",
        ),
    ],
    ..oracle::AETHER_POISONER
};

pub static EXTRA: &[&CardDef] = &[&tokens::SERVO];

use cantrip_api::*;
use cantrip_mechanics::{effects, energy, triggers::{THIS_ATTACKS, THIS_ENTERS}};
use cantrip_oracle as oracle;

/// "Whenever this creature attacks, you may pay {E}{E}. If you do, create a 1/1 colorless Servo artifact creature token." (CR 603.2,
/// 118.12, 111.1, 107.14): the shared Aether payment, `energy::may_pay_energy_create_a_servo` with two energy.
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(THIS_ENTERS, effects::you_get_energy::<2>, "When this creature enters, you get {E}{E} (two energy counters)."),
        triggered(
            THIS_ATTACKS,
            energy::may_pay_energy_create_a_servo::<2>,
            "Whenever this creature attacks, you may pay {E}{E}. If you do, create a 1/1 colorless Servo artifact creature token.",
        ),
    ],
    ..oracle::AETHER_INSPECTOR
};

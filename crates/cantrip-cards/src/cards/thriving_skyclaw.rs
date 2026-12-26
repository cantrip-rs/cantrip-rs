use cantrip_api::*;
use cantrip_mechanics::{effects, energy, triggers::{THIS_ATTACKS, THIS_ENTERS}};
use cantrip_oracle as oracle;

/// "Whenever this creature attacks, you may pay {E}{E}{E}. If you do, put a +1/+1 counter on it." (CR 603.2, 118.12, 107.14): the
/// shared Thriving payment, `energy::may_pay_energy_put_plus_one_counter_on_this` with three energy.
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(THIS_ENTERS, effects::you_get_energy::<3>, "When this creature enters, you get {E}{E}{E} (three energy counters)."),
        triggered(
            THIS_ATTACKS,
            energy::may_pay_energy_put_plus_one_counter_on_this::<3>,
            "Whenever this creature attacks, you may pay {E}{E}{E}. If you do, put a +1/+1 counter on it.",
        ),
    ],
    ..oracle::THRIVING_SKYCLAW
};

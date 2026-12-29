use cantrip_api::*;
use cantrip_mechanics::{effects, energy, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::THIS_ENTERS, effects::you_get_energy::<2>, "When this creature enters, you get {E}{E} (two energy counters)."),
        triggered(
            triggers::THIS_ATTACKS,
            energy::may_pay_energy_put_plus_one_counter_on_this::<2>,
            "Whenever this creature attacks, you may pay {E}{E}. If you do, put a +1/+1 counter on it.",
        ),
    ],
    ..oracle::SCRAPPER_CHAMPION
};

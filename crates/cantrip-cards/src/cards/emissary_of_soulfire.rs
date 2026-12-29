use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::THIS_ENTERS, effects::you_get_energy::<3>, "When this creature enters, you get {E}{E}{E} (three energy counters)."),
        ability(
            Cost::pay_energy(2),
            effects::put_counters_on_target::<{ CounterKind::Exalted as usize }, 1>,
            "Pay {E}{E}: Put an exalted counter on target creature you control. Activate only as a sorcery. (Whenever a creature you control attacks alone, it gets +1/+1 until end of turn for each instance of exalted among permanents you control.)",
        )
        .sorcery_speed()
        .targets(&[targets::CREATURE_YOU_CONTROL]),
    ],
    ..oracle::EMISSARY_OF_SOULFIRE
};

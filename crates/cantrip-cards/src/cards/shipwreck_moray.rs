use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::triggers::THIS_ENTERS;
use cantrip_oracle as oracle;

/// "When this creature enters, you get {E}{E}{E}{E} (four energy counters)." (CR 603.6a, 107.14).
/// "Pay {E}: This creature gets +2/-2 until end of turn." (CR 602.2, 611.2a): one counter is paid on activation, and the
/// effect is `effects::this_gets::<2, -2>`.
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(THIS_ENTERS, effects::you_get_energy::<4>, "When this creature enters, you get {E}{E}{E}{E} (four energy counters)."),
        ability(Cost::pay_energy(1), effects::this_gets::<2, -2>, "Pay {E}: This creature gets +2/-2 until end of turn."),
    ],
    ..oracle::SHIPWRECK_MORAY
};

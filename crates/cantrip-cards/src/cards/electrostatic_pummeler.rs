use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::triggers::THIS_ENTERS;
use cantrip_oracle as oracle;

/// "When this creature enters, you get {E}{E}{E} (three energy counters)." (CR 603.6a, 107.14).
/// "Pay {E}{E}{E}: This creature gets +X/+X until end of turn, where X is its power." (CR 611.2a, 608.2h): the counters are the whole
/// cost, and the shared helper reads X as the ability resolves.
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(THIS_ENTERS, effects::you_get_energy::<3>, "When this creature enters, you get {E}{E}{E} (three energy counters)."),
        ability(
            Cost::pay_energy(3),
            effects::this_gets_plus_x_x_for_this_power,
            "Pay {E}{E}{E}: This creature gets +X/+X until end of turn, where X is its power.",
        ),
    ],
    ..oracle::ELECTROSTATIC_PUMMELER
};

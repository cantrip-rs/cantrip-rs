use cantrip_api::*;
use cantrip_mechanics::triggers::THIS_ENTERS;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "When this creature enters, you get {E}{E}" (CR 603.6a, 107.14) and "{T}, Pay {E}: Tap target creature." (CR 602.2): the
/// activated ability's cost is {T} and one energy counter, and its effect is `effects::tap_targets`.
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(THIS_ENTERS, effects::you_get_energy::<2>, "When this creature enters, you get {E}{E} (two energy counters)."),
        ability(TAP.and(Cost::pay_energy(1)), effects::tap_targets, "{T}, Pay {E}: Tap target creature.").targets(&[targets::CREATURE]),
    ],
    ..oracle::SOLSTICE_ZEALOT
};

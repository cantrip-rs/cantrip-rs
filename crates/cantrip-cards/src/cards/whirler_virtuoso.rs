use cantrip_api::*;
use cantrip_mechanics::tokens::{self, THOPTER};
use cantrip_mechanics::{effects, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "When this creature enters, you get {E}{E}{E} (three energy counters)." (CR 603.6a, 107.14).
/// "Pay {E}{E}{E}: Create a 1/1 colorless Thopter artifact creature token with flying." (CR 111.1, 602.2): the counters are the
/// whole cost, so the ability does not tap the creature.
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(THIS_ENTERS, effects::you_get_energy::<3>, "When this creature enters, you get {E}{E}{E} (three energy counters)."),
        ability(
            Cost::pay_energy(3),
            tokens::create_a_thopter,
            "Pay {E}{E}{E}: Create a 1/1 colorless Thopter artifact creature token with flying.",
        ),
    ],
    ..oracle::WHIRLER_VIRTUOSO
};

pub static EXTRA: &[&CardDef] = &[&THOPTER];

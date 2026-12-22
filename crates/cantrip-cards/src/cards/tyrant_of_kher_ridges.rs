use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::targets;
use cantrip_mechanics::triggers;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    labels: &[
        "Flying",
    ],
    abilities: &[
        // The target is chosen as the trigger goes on the stack (CR 603.3d); the Tyrant deals the damage (CR 120.3).
        triggered(triggers::THIS_ENTERS, effects::damage_first_target::<4>, "When this creature enters, it deals 4 damage to any target.")
            .targets(&[targets::ANY]),
        ability(
            cost("{R}"),
            effects::this_gets::<1, 0>,
            "{R}: This creature gets +1/+0 until end of turn.",
        ),
    ],
    ..oracle::TYRANT_OF_KHER_RIDGES
};

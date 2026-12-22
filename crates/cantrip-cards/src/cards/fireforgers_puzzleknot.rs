use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::targets;
use cantrip_mechanics::triggers;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        // The target is chosen as the trigger goes on the stack (CR 603.3d); the artifact deals the damage (CR 120.3).
        triggered(triggers::THIS_ENTERS, effects::damage_first_target::<1>, "When this artifact enters, it deals 1 damage to any target.")
            .targets(&[targets::ANY]),
        ability(
        cost("{2}{R}").and(SACRIFICE_THIS),
        effects::damage_first_target::<1>,
        "{2}{R}, Sacrifice this artifact: It deals 1 damage to any target.",
    )
    .targets(&[targets::ANY]),
    ],
    ..oracle::FIREFORGERS_PUZZLEKNOT
};

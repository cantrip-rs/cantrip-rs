use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "Whenever you cast an instant or sorcery spell, you get {E}{E} (two energy counters)." (CR 603.2, 107.14): the trigger goes on
/// the stack above the spell it was cast with, so it resolves first.
/// "{T}, Pay {E}{E}{E}{E}{E}: This artifact deals 3 damage to any target." (CR 602.2, 120.3): the {T} and five counters are the
/// cost; the artifact is not a creature, so it has no summoning sickness to wait out.
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::INSTANT_OR_SORCERY_YOU_CAST,
            effects::you_get_energy::<2>,
            "Whenever you cast an instant or sorcery spell, you get {E}{E} (two energy counters).",
        ),
        ability(
            TAP.and(Cost::pay_energy(5)),
            effects::damage_first_target::<3>,
            "{T}, Pay {E}{E}{E}{E}{E}: This artifact deals 3 damage to any target.",
        )
        .targets(&[targets::ANY]),
    ],
    ..oracle::DYNAVOLT_TOWER
};

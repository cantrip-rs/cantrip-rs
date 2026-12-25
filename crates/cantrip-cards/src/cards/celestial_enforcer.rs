use cantrip_api::*;
use cantrip_mechanics::{effects, targets, you_control_a_creature_with_flying};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{1}{W}").and(TAP),
        effects::tap_targets,
        "{1}{W}, {T}: Tap target creature. Activate only if you control a creature with flying.",
    )
    .targets(&[targets::CREATURE])
    .condition(you_control_a_creature_with_flying)],
    ..oracle::CELESTIAL_ENFORCER
};

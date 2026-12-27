use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "{R}{R}, {T}: This creature deals 2 damage to target creature." (CR 602.1, 120.3): the creature is the source of the damage.
///
/// "{W}{W}, {T}: Target creature gains protection from the color of your choice until end of turn." (CR 602.1, 702.16a, 611.2a):
/// the target may be any creature, and the color is chosen as the ability resolves (CR 608.2d).
pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(cost("{R}{R}").and(TAP), effects::damage_first_target::<2>, "{R}{R}, {T}: This creature deals 2 damage to target creature.")
            .targets(&[targets::CREATURE]),
        ability(
            cost("{W}{W}").and(TAP),
            effects::target_creature_gains_protection_from_chosen_color,
            "{W}{W}, {T}: Target creature gains protection from the color of your choice until end of turn.",
        )
        .targets(&[targets::CREATURE]),
    ],
    ..oracle::THORNSCAPE_MASTER
};

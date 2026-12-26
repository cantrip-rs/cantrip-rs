use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "This creature deals 1 damage to target attacking or blocking creature" (CR 120.3, 608.2b): the shared first-target damage of 1.
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggers::EXALTED,
        ability(cost("{W}").and(TAP), effects::damage_first_target::<1>, "{W}, {T}: This creature deals 1 damage to target attacking or blocking creature.")
            .targets(&[targets::ATTACKING_OR_BLOCKING_CREATURE]),
    ],
    ..oracle::DAWNRAY_ARCHER
};

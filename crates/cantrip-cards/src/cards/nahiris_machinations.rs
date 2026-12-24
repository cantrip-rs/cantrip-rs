use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "At the beginning of combat on your turn, target creature you control gains indestructible until end of turn" (CR 603.1,
/// 702.12b). "{1}{R}: This enchantment deals 1 damage to target blocking creature" (CR 115.1, 120.3, 509.1).
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::BEGINNING_OF_YOUR_COMBAT,
            effects::target_creature_gains_indestructible,
            "At the beginning of combat on your turn, target creature you control gains indestructible until end of turn.",
        )
        .targets(&[targets::CREATURE_YOU_CONTROL]),
        ability(
            cost("{1}{R}"),
            effects::damage_first_target::<1>,
            "{1}{R}: This enchantment deals 1 damage to target blocking creature.",
        )
        .targets(&[targets::BLOCKING_CREATURE]),
    ],
    ..oracle::NAHIRIS_MACHINATIONS
};

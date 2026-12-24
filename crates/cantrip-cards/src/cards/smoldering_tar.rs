use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// Enchantment: "At the beginning of your upkeep, target player loses 1 life" (`triggers::YOUR_UPKEEP`, the chosen player loses 1)
/// and "Sacrifice this enchantment: It deals 4 damage to target creature. Activate only as a sorcery." The target is chosen when the
/// ability is put on the stack, before its sacrifice cost is paid (CR 601.2c, 601.2h), and the sacrifice is the whole cost (CR 701.21a).
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::YOUR_UPKEEP,
            effects::target_player_loses_life::<1>,
            "At the beginning of your upkeep, target player loses 1 life.",
        )
        .targets(&[targets::PLAYER]),
        ability(SACRIFICE_THIS, effects::damage_first_target::<4>, "Sacrifice this enchantment: It deals 4 damage to target creature. Activate only as a sorcery.")
            .sorcery_speed()
            .targets(&[targets::CREATURE]),
    ],
    ..oracle::SMOLDERING_TAR
};

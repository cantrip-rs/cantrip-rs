use cantrip_api::*;
use cantrip_mechanics::{mentor, targets::filters};
use cantrip_oracle as oracle;

/// "This creature can't attack alone" and "can't block alone" (CR 508.1c, 509.1b): a restriction on the whole declaration.
pub static CARD: CardDef = CardDef {
    abilities: &[mentor::MENTOR],
    combat_groups: &[
        CombatGroupRule { role: CombatRole::Attacker, about: Some(filters::this_permanent), at_least: 2, at_most: u32::MAX },
        CombatGroupRule { role: CombatRole::Blocker, about: Some(filters::this_permanent), at_least: 2, at_most: u32::MAX },
    ],
    ..oracle::WOJEK_BODYGUARD
};

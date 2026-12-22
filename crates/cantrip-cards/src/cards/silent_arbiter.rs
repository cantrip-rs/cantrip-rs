use cantrip_api::*;
use cantrip_oracle as oracle;

/// "No more than one creature can attack each combat. No more than one creature can block each combat." (CR 508.1c, 509.1b):
/// the limits apply to every player, each role on its own.
pub static CARD: CardDef = CardDef {
    combat_groups: &[
        CombatGroupRule { role: CombatRole::Attacker, about: None, at_least: 0, at_most: 1 },
        CombatGroupRule { role: CombatRole::Blocker, about: None, at_least: 0, at_most: 1 },
    ],
    ..oracle::SILENT_ARBITER
};

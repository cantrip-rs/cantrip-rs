use cantrip_api::*;
use cantrip_mechanics::{fight, targets};
use cantrip_oracle as oracle;

/// Justice Strike: "Target creature deals damage to itself equal to its power." (CR 120.3, 608.2c): an instant.
/// Its one target is the creature that deals the damage and takes it (CR 120.3): the shared `fight::targets_damage_itself`
/// reads its power as the spell resolves, and a target that is no longer legal takes nothing (CR 608.2b).
pub static CARD: CardDef = CardDef { spell: spell(&[targets::CREATURE], fight::targets_damage_itself), ..oracle::JUSTICE_STRIKE };

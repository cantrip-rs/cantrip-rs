use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "At the beginning of each upkeep, this creature deals 3 damage to any target." (CR 603.2, 503.1a, 120.3): a trigger at the
/// beginning of every upkeep, and its controller chooses the target as it is put on the stack (CR 603.3d).
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::EACH_UPKEEP,
        effects::damage_first_target::<3>,
        "At the beginning of each upkeep, this creature deals 3 damage to any target.",
    )
    .targets(&[targets::ANY])],
    ..oracle::MAGMATIC_FORCE
};

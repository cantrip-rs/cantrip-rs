use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "When this creature enters or dies, proliferate." One ability on both events (CR 603.6a, 603.10a); the death is looked
/// back on as the creature last existed, and the proliferate takes no target.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS_OR_DIES,
        effects::proliferate,
        "When this creature enters or dies, proliferate.",
    )],
    ..oracle::GULPING_SCRAPTRAP
};

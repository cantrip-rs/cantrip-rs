use cantrip_api::*;
use cantrip_mechanics::{effects, triggers::THIS_DIES};
use cantrip_oracle as oracle;

/// "When this creature dies, it deals 2 damage to you" (CR 120.3, 603.10a): dealt by the creature as it last existed on the
/// battlefield (CR 113.7a, 608.2h) to the ability's controller, the creature's controller when it died.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(THIS_DIES, effects::source_deals_to_controller::<2>, "When this creature dies, it deals 2 damage to you.")],
    ..oracle::SMOLDERING_EFREET
};

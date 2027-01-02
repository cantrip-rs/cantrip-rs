use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers::THIS_DIES};
use cantrip_oracle as oracle;

/// "Enchant creature. When this Aura is put into a graveyard from the battlefield, destroy target nonblack creature." (CR 303.4,
/// 603.10a): the trigger looks back at the Aura as it left the battlefield; the destroy happens only if the target is still legal
/// as the ability resolves (CR 608.2b).
pub static CARD: CardDef = CardDef {
    enchant: Some(targets::CREATURE),
    abilities: &[triggered(THIS_DIES, effects::destroy_first_target, "When this Aura is put into a graveyard from the battlefield, destroy target nonblack creature.")
        .targets(&[targets::NONBLACK_CREATURE])],
    ..oracle::CHIME_OF_NIGHT
};

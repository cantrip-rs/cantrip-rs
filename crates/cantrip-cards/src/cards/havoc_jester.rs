use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "Whenever you sacrifice a permanent, this creature deals 1 damage to any target." (CR 701.21a, 603.10a.) Havoc Jester
/// triggers for itself too, and for each permanent sacrificed together with it (CR 603.2c).
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOU_SACRIFICE_A_PERMANENT,
        effects::damage_first_target::<1>,
        "Whenever you sacrifice a permanent, this creature deals 1 damage to any target.",
    )
    .targets(&[targets::ANY])],
    ..oracle::HAVOC_JESTER
};

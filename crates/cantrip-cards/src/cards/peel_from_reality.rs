use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Return target creature you control and target creature you don't control to their owners' hands." (CR 400.3, 608.2b): together;
/// one that is no longer legal does not stop the other.
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE_YOU_CONTROL, targets::CREATURE_YOU_DONT_CONTROL], effects::return_each_target_to_hand),
    ..oracle::PEEL_FROM_REALITY
};

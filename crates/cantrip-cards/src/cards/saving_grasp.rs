use cantrip_api::*;
use cantrip_mechanics::{effects, flashback, targets};
use cantrip_oracle as oracle;

/// "Return target creature you own to your hand." (CR 400.3, 608.2b): the owner's creature, whoever controls it.
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE_YOU_OWN], effects::return_first_target_to_hand),
    ways: &[flashback::way(cost("{W}"), "Flashback {W}")],
    ..oracle::SAVING_GRASP
};

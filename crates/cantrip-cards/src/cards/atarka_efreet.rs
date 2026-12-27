use cantrip_api::*;
use cantrip_mechanics::{effects, megamorph, targets, triggers::THIS_TURNED_FACE_UP};
use cantrip_oracle as oracle;

/// "When this creature is turned face up, it deals 1 damage to any target" (CR 702.37e, 120.3): the target is chosen as the trigger
/// goes on the stack; with it gone nothing is dealt (CR 608.2b). Megamorph {2}{R} (CR 702.37b).
pub static CARD: CardDef = CardDef {
    ways: &[megamorph::way(Cost::mana(mana("{2}{R}")), "Megamorph {2}{R}")],
    abilities: &[triggered(THIS_TURNED_FACE_UP, effects::damage_first_target::<1>, "When this creature is turned face up, it deals 1 damage to any target.")
        .targets(&[targets::ANY])],
    ..oracle::ATARKA_EFREET
};

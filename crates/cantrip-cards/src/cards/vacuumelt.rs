use cantrip_api::*;
use cantrip_mechanics::{effects, replicate, targets};
use cantrip_oracle as oracle;

/// "Return target creature to its owner's hand." (CR 400.3, 608.2b). Replicated for {2}{U} each time it is paid (CR 702.56a, 707.10c).
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], effects::return_first_target_to_hand),
    kicker: multikicker(mana("{2}{U}")),
    abilities: &[replicate::trigger("Replicate {2}{U} (When you cast this spell, copy it for each time you paid its replicate cost. You may choose new targets for the copies.)")],
    ..oracle::VACUUMELT
};

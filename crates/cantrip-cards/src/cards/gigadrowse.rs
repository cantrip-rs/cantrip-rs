use cantrip_api::*;
use cantrip_mechanics::{effects, replicate, targets};
use cantrip_oracle as oracle;

/// Tap target permanent (CR 701.26a). Replicated for {U} each time it is paid (CR 702.56a, 707.10c).
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::PERMANENT], effects::tap_targets),
    kicker: multikicker(mana("{U}")),
    abilities: &[replicate::trigger("Replicate {U} (When you cast this spell, copy it for each time you paid its replicate cost. You may choose new targets for the copies.)")],
    ..oracle::GIGADROWSE
};

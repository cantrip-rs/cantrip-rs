use cantrip_api::*;
use cantrip_mechanics::{effects, replicate, targets};
use cantrip_oracle as oracle;

/// "Destroy target artifact." (CR 701.8a), replicated for {R} each time it is paid (CR 702.56a, 707.10c).
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::ARTIFACT], effects::destroy_first_target),
    kicker: multikicker(mana("{R}")),
    abilities: &[replicate::trigger("Replicate {R} (When you cast this spell, copy it for each time you paid its replicate cost. You may choose new targets for the copies.)")],
    ..oracle::SHATTERING_SPREE
};

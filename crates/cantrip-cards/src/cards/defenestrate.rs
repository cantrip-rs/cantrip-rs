use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Destroy target creature without flying." (CR 702.9, 701.8a, 608.2b)
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE_WITHOUT_FLYING], effects::destroy_first_target),
    ..oracle::DEFENESTRATE
};

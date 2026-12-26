use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Destroy target creature. Scry 1." (CR 701.8a, 701.22a).
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], effects::destroy_first_target_then_scry::<1>),
    ..oracle::GET_THE_POINT
};

use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

// "This spell can't be countered" is the core keyword of its content file (CR 101.2).
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], effects::target_creature_gets_x_times::<-1, -1>),
    ..oracle::SLICE_FROM_THE_SHADOWS
};

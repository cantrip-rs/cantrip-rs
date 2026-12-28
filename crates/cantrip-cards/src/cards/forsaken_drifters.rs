use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// When this creature dies, its controller mills four cards (CR 700.4, 701.17a).
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(triggers::THIS_DIES, effects::you_mill::<4>, "When this creature dies, mill four cards.")],
    ..oracle::FORSAKEN_DRIFTERS
};

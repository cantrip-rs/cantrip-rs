use cantrip_api::*;
use cantrip_mechanics::{the_ring, triggers};
use cantrip_oracle as oracle;

/// "When this creature dies, the Ring tempts you" (CR 700.4, 603.10a, 701.54a). Menace (CR 702.111) is in the characteristics.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(triggers::THIS_DIES, the_ring::the_ring_tempts_you, "When this creature dies, the Ring tempts you.")],
    ..oracle::ROHIRRIM_LANCER
};

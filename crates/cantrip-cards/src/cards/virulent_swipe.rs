use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Target creature gets +2/+0 and gains deathtouch until end of turn." (CR 611.2a, 702.2, 608.2b).
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], effects::target_creature_gets_and_gains_deathtouch::<2, 0>),
    rebound: true,
    ..oracle::VIRULENT_SWIPE
};

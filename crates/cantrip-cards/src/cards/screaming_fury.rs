use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Target creature gets +5/+0 and gains haste until end of turn." (CR 611.2a, 702.10, 608.2b)
pub static CARD: CardDef = CardDef { spell: spell(&[targets::CREATURE], effects::target_creature_gets_and_gains_haste::<5, 0>), ..oracle::SCREAMING_FURY };

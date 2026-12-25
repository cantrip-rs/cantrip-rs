use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Target creature gets +1/+1 and gains reach until end of turn." (CR 611.2a, 702.17, 608.2b)
pub static CARD: CardDef = CardDef { spell: spell(&[targets::CREATURE], effects::target_creature_gets_and_gains_reach::<1, 1>), ..oracle::SNARE_THE_SKIES };

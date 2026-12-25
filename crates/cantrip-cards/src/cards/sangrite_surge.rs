use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Target creature gets +3/+3 and gains double strike until end of turn." (CR 611.2a, 702.4, 608.2b)
pub static CARD: CardDef = CardDef { spell: spell(&[targets::CREATURE], effects::target_creature_gets_and_gains_double_strike::<3, 3>), ..oracle::SANGRITE_SURGE };

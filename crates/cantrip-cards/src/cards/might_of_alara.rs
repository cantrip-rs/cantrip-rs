use cantrip_api::*;
use cantrip_mechanics::{domain::target_creature_gets_per_type, targets};
use cantrip_oracle as oracle;

/// "Domain \u{2014} Target creature gets +1/+1 until end of turn for each basic land type among lands you control." (CR 611.2a, 305.6).
pub static CARD: CardDef = CardDef { spell: spell(&[targets::CREATURE], target_creature_gets_per_type::<1, 1>), ..oracle::MIGHT_OF_ALARA };

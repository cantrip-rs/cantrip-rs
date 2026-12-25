use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Target creature gets +1/+7 until end of turn." (CR 611.2a): the creature is the spell's only target, checked as it resolves (CR 608.2b).
pub static CARD: CardDef = CardDef { spell: spell(&[targets::CREATURE], effects::target_creature_gets::<1, 7>), ..oracle::AEGIS_OF_THE_HEAVENS };

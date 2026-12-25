use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Target creature gets +1/+2 and gains deathtouch until end of turn." (CR 611.2a): one instruction, the creature being the target.
pub static CARD: CardDef = CardDef { spell: spell(&[targets::CREATURE], effects::target_creature_gets_and_gains_deathtouch::<1, 2>), ..oracle::COAT_WITH_VENOM };

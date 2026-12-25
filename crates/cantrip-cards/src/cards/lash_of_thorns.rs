use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Target creature gets +2/+1 and gains deathtouch until end of turn." (CR 611.2a): one instruction, the creature being the target.
pub static CARD: CardDef = CardDef { spell: spell(&[targets::CREATURE], effects::target_creature_gets_and_gains_deathtouch::<2, 1>), ..oracle::LASH_OF_THORNS };

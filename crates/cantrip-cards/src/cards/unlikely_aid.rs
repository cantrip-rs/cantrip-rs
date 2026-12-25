use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Target creature gets +2/+0 and gains indestructible until end of turn." (CR 611.2a): one instruction, the creature being the target.
pub static CARD: CardDef = CardDef { spell: spell(&[targets::CREATURE], effects::target_creature_gets_and_gains_indestructible::<2, 0>), ..oracle::UNLIKELY_AID };

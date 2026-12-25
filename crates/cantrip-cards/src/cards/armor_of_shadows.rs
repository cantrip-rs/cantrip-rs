use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Until end of turn, target creature gets +1/+0 and gains indestructible." (CR 611.2a): one instruction, the creature being the target.
pub static CARD: CardDef = CardDef { spell: spell(&[targets::CREATURE], effects::target_creature_gets_and_gains_indestructible::<1, 0>), ..oracle::ARMOR_OF_SHADOWS };

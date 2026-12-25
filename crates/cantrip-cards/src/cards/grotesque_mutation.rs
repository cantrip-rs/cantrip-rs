use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Target creature gets +3/+1 and gains lifelink until end of turn." (CR 611.2a): one instruction, the creature being the target.
pub static CARD: CardDef = CardDef { spell: spell(&[targets::CREATURE], effects::target_creature_gets_and_gains_lifelink::<3, 1>), ..oracle::GROTESQUE_MUTATION };

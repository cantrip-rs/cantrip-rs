use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Target creature gets +6/+6 until end of turn." (CR 611.2a)
pub static CARD: CardDef = CardDef { spell: spell(&[targets::CREATURE], effects::target_creature_gets::<6, 6>), ..oracle::BECOME_IMMENSE };

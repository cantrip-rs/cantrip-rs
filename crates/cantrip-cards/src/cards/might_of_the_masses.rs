use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Target creature gets +1/+1 until end of turn for each creature you control." The creatures are counted once, as the spell
/// resolves (CR 608.2h, 611.2a); nothing if the target is no longer legal (CR 608.2b).
pub static CARD: CardDef = CardDef { spell: spell(&[targets::CREATURE], effects::target_creature_gets_plus_x_x_for_creatures_you_control), ..oracle::MIGHT_OF_THE_MASSES };

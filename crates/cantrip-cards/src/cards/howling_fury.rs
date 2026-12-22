use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

// "Target creature gets +4/+0 until end of turn" (CR 611.2a, 613.4c): only the power changes, up by four; the toughness is untouched. A sorcery, so it is cast only in a main phase with the stack empty (CR 307.1).
pub static CARD: CardDef = CardDef { spell: spell(&[targets::CREATURE], effects::target_creature_gets::<4, 0>), ..oracle::HOWLING_FURY };

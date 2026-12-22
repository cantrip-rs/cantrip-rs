use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

// "Target creature gets -7/-0 until end of turn" (CR 611.2a, 613.4c): only the power changes, down by seven (it can go negative); the toughness is untouched, so this never kills the creature by itself.
pub static CARD: CardDef = CardDef { spell: spell(&[targets::CREATURE], effects::target_creature_gets::<-7, 0>), ..oracle::DISORIENT };

use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

// "Target creature gets +7/+7 until end of turn" (CR 611.2a, 613.4c): power and toughness both rise by seven until end of turn, then fall back at cleanup (CR 514.2).
pub static CARD: CardDef = CardDef { spell: spell(&[targets::CREATURE], effects::target_creature_gets::<7, 7>), ..oracle::MIGHT_OF_OAKS };

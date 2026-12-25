use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Target creature gets -X/-X until end of turn." (CR 107.3a, 611.2a): X is the number announced for the spell, paid as its {X} cost.
pub static CARD: CardDef = CardDef { spell: spell(&[targets::CREATURE], effects::target_creature_gets_x_times::<-1, -1>), ..oracle::DEATH_WIND };

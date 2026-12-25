use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Target creature gets +4/+4 until end of turn. Scry 2." (CR 611.2a, 701.22a). A target gone as the spell resolves means no scry (CR 608.2b).
pub static CARD: CardDef =
    CardDef { spell: spell(&[targets::CREATURE], effects::target_creature_gets_then_scry::<4, 4, 2>), ..oracle::FEROCIOUS_CHARGE };

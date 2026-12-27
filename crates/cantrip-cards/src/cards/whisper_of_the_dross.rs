use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Target creature gets -1/-1 until end of turn. Proliferate." (CR 701.34a, 608.2c.)
pub static CARD: CardDef =
    CardDef { spell: spell(&[targets::CREATURE], effects::target_creature_gets_then_proliferate::<-1, -1>), ..oracle::WHISPER_OF_THE_DROSS };

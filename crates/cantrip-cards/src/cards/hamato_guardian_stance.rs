use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Target creature gets +1/+3 and gains flying until end of turn. Scry 1." (CR 611.2a, 701.22a). A target gone as the spell resolves means
/// no scry (CR 608.2b).
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], |g, item| effects::target_creature_gets_and_gains_then_scry(g, item, 1, 3, Keyword::Flying, 1)),
    ..oracle::HAMATO_GUARDIAN_STANCE
};

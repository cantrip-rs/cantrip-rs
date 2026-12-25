use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Target creature gets +1/+0 and gains first strike until end of turn. Scry 1." (CR 611.2a, 701.22a). A target gone as the spell resolves means
/// no scry (CR 608.2b).
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], |g, item| effects::target_creature_gets_and_gains_then_scry(g, item, 1, 0, Keyword::FirstStrike, 1)),
    ..oracle::KINDLED_HEROISM
};

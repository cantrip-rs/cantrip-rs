use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Target creature gets +2/+1 and gains haste until end of turn. Scry 1." (CR 611.2a, 701.22a, 702.10): if the target is no longer
/// legal, the spell does not resolve and there is no scry either (CR 608.2b).
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], |g, item| effects::target_creature_gets_and_gains_then_scry(g, item, 2, 1, Keyword::Haste, 1)),
    ..oracle::SAMUTS_SPRINT
};

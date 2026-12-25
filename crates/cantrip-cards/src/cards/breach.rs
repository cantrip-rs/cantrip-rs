use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Target creature gets +2/+0 and gains fear until end of turn." (CR 611.2a, 702.36, 608.2b)
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], |g, item| effects::target_creature_gets_and_gains(g, item, 2, 0, Keyword::Fear)),
    ..oracle::BREACH
};

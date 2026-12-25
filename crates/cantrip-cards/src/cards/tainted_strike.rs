use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Target creature gets +1/+0 and gains infect until end of turn." (CR 611.2a, 702.90, 608.2b)
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], |g, item| effects::target_creature_gets_and_gains(g, item, 1, 0, Keyword::Infect)),
    ..oracle::TAINTED_STRIKE
};

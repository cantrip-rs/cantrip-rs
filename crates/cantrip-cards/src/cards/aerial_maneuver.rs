use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Target creature gets +1/+1 and gains flying and first strike until end of turn." (CR 611.2a, 702.7, 702.9, 608.2b)
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], |g, item| {
        effects::target_creature_gets_and_gains_all(g, item, 1, 1, &[Keyword::Flying, Keyword::FirstStrike])
    }),
    ..oracle::AERIAL_MANEUVER
};

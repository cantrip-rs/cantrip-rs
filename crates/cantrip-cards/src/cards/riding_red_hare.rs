use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Target creature gets +3/+3 and gains horsemanship until end of turn." (CR 611.2a, 702.31b): one instruction, the creature being the target.
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], |g, item| effects::target_creature_gets_and_gains(g, item, 3, 3, Keyword::Horsemanship)),
    ..oracle::RIDING_RED_HARE
};

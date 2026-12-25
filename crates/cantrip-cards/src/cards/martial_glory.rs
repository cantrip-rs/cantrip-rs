use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Target creature gets +3/+0 until end of turn. Target creature gets +0/+3 until end of turn." (CR 115.3, 611.2a): one sentence per
/// target word, each checked as the spell resolves (CR 608.2b), so a target gone leaves the other sentence to its creature.
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE, targets::CREATURE], |g, item| effects::each_target_creature_gets(g, item, &[(3, 0), (0, 3)])),
    ..oracle::MARTIAL_GLORY
};

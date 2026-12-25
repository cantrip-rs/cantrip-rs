use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// Three sentences "Target creature gets +1/+1 until end of turn." (CR 115.3, 611.2a): one per target word, each checked as the spell
/// resolves (CR 608.2b). The same creature may be chosen for more than one word, and then it gets each sentence's bonus.
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE, targets::CREATURE, targets::CREATURE], |g, item| {
        effects::each_target_creature_gets(g, item, &[(1, 1), (1, 1), (1, 1)])
    }),
    ..oracle::SEEDS_OF_STRENGTH
};

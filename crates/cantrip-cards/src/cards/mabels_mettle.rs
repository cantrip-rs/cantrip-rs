use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Target creature gets +2/+2 until end of turn. Up to one other target creature gets +1/+1 until end of turn." (CR 611.2a)
/// A target that is no longer legal as the spell resolves is left alone and the other still gets its bonus (CR 608.2b).
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE, targets::CREATURE_OTHER_THAN_THOSE_CHOSEN.between(0, 1)], |g, item| {
        effects::each_target_creature_gets(g, item, &[(2, 2), (1, 1)])
    }),
    ..oracle::MABELS_METTLE
};

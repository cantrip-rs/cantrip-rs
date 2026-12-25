use cantrip_api::*;
use cantrip_mechanics::{affinity, effects, lands, targets};
use cantrip_oracle as oracle;

/// "Target creature gets +2/+0 and gains lifelink and indestructible until end of turn." (CR 611.2a)
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], |g, item| {
        effects::target_creature_gets_and_gains_all(g, item, 2, 0, &[Keyword::Lifelink, Keyword::Indestructible])
    }),
    own_cost_changes: &[affinity::for_creature_type::<{ lands::sub(Subtype::Lizard) }>],
    ..oracle::SCALES_OF_SHALE
};

use cantrip_api::*;
use cantrip_mechanics::{bolster, effects, targets};
use cantrip_oracle as oracle;

/// "Destroy target creature with flying. Bolster 2."
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE_WITH_FLYING], |g, item| {
        effects::destroy_first_target(g, item)?;
        bolster::effect::<2>(g, item)
    }),
    ..oracle::PINION_FEAST
};

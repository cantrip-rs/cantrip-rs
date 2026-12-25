use cantrip_api::*;
use cantrip_mechanics::{bolster, effects, targets};
use cantrip_oracle as oracle;

/// "Destroy target attacking or blocking creature. Bolster 1."
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::ATTACKING_OR_BLOCKING_CREATURE], |g, item| {
        effects::destroy_first_target(g, item)?;
        bolster::effect::<1>(g, item)
    }),
    ..oracle::ENDURING_VICTORY
};

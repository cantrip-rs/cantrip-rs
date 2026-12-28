use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "{X}{R}, Sacrifice this creature: It deals X damage to target creature." (CR 107.3a, 120.3): the X paid as the ability was activated
pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{X}{R}").and(SACRIFICE_THIS),
        effects::damage_first_target_x,
        "{X}{R}, Sacrifice this creature: It deals X damage to target creature.",
    )
    .targets(&[targets::CREATURE])],
    ..oracle::PAIN_KAMI
};

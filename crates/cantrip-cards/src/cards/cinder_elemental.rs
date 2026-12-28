use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{X}{R}").and(TAP).and(SACRIFICE_THIS),
        effects::damage_first_target_x,
        "{X}{R}, {T}, Sacrifice this creature: It deals X damage to any target.",
    )
    .targets(&[targets::ANY])],
    ..oracle::CINDER_ELEMENTAL
};

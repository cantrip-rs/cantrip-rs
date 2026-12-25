use cantrip_api::*;
use cantrip_mechanics::{lands, regenerate, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{G}, {T}").and(sacrifice(1, targets::filters::land_type::<{ lands::sub(Subtype::Forest) }>)),
        regenerate::target_effect,
        "{G}, {T}, Sacrifice a Forest: Regenerate target creature.",
    )
    .targets(&[targets::CREATURE])],
    ..oracle::TEL_JILAD_LIFEBREATHER
};

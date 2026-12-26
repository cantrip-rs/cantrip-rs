use cantrip_api::*;
use cantrip_mechanics::{lands, morph, regenerate, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{1}{B}"), regenerate::target_effect, "{1}{B}: Regenerate target Zombie.")
        .targets(&[target(targets::permanent_of_subtype::<{ lands::sub(Subtype::Zombie) }>)])],
    ways: &[morph::way(cost("{2}{B}"), "Morph {2}{B}")],
    ..oracle::BONEKNITTER
};

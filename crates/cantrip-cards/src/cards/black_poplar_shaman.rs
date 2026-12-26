use cantrip_api::*;
use cantrip_mechanics::{lands, regenerate, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{2}{B}"), regenerate::target_effect, "{2}{B}: Regenerate target Treefolk.")
        .targets(&[target(targets::permanent_of_subtype::<{ lands::sub(Subtype::Treefolk) }>)])],
    ..oracle::BLACK_POPLAR_SHAMAN
};

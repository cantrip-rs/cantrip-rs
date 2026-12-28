use cantrip_api::*;
use cantrip_mechanics::{effects, lands, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(SACRIFICE_THIS, effects::destroy_first_target, "Sacrifice this creature: Destroy target Ninja.")
        .targets(&[target(targets::permanent_of_subtype::<{ lands::sub(Subtype::Ninja) }>)])],
    ..oracle::NEZUMI_SHADOW_WATCHER
};

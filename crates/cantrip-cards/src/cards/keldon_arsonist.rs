use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "{1}, Sacrifice two lands: Destroy target land." (CR 602.2, 701.8, 701.21a).
pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{1}").and(sacrifice(2, targets::filters::land)), effects::destroy_first_target, "{1}, Sacrifice two lands: Destroy target land.")
        .targets(&[targets::LAND])],
    ..oracle::KELDON_ARSONIST
};

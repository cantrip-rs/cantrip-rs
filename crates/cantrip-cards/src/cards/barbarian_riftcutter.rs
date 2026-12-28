use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{R}").and(SACRIFICE_THIS), effects::destroy_first_target, "{R}, Sacrifice this creature: Destroy target land.")
        .targets(&[targets::LAND])],
    ..oracle::BARBARIAN_RIFTCUTTER
};

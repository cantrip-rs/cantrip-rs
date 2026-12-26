use cantrip_api::*;
use cantrip_mechanics::{regenerate, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(sacrifice(1, targets::filters::creature), regenerate::target_effect, "Sacrifice a creature: Regenerate target creature.")
        .targets(&[targets::CREATURE])],
    ..oracle::FANATICAL_DEVOTION
};

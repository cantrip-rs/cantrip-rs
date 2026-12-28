use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{B}{B}"), effects::destroy_first_target, "{B}{B}: Destroy target creature blocking this creature.")
        .targets(&[targets::CREATURE_BLOCKING_SOURCE])],
    ..oracle::KNIGHT_OF_DUSK
};

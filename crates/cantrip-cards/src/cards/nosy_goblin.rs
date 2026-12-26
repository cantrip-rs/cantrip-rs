use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(TAP.and(SACRIFICE_THIS), effects::destroy_first_target, "{T}, Sacrifice this creature: Destroy target face-down creature.")
        .targets(&[targets::FACE_DOWN_CREATURE])],
    ..oracle::NOSY_GOBLIN
};

use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Destroy target nonlegendary creature." (CR 701.8a, 205.4a, 608.2b)
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::NONLEGENDARY_CREATURE], effects::destroy_first_target),
    ..oracle::CAST_DOWN
};

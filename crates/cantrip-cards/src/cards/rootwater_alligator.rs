use cantrip_api::*;
use cantrip_mechanics::{lands, regenerate, targets};
use cantrip_oracle as oracle;

/// "Sacrifice a Forest: Regenerate this creature." (CR 701.19a, 118.3).
pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        sacrifice(1, targets::filters::land_type::<{ lands::sub(Subtype::Forest) }>),
        regenerate::this_effect,
        "Sacrifice a Forest: Regenerate this creature.",
    )],
    ..oracle::ROOTWATER_ALLIGATOR
};

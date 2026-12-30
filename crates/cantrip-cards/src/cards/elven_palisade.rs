use cantrip_api::*;
use cantrip_mechanics::{effects, lands, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        Cost::sacrifice(1, targets::filters::land_type::<{ lands::sub(Subtype::Forest) }>),
        effects::target_creature_gets::<-3, 0>,
        "Sacrifice a Forest: Target attacking creature gets -3/-0 until end of turn.",
    )
    .targets(&[targets::ATTACKING_CREATURE])],
    ..oracle::ELVEN_PALISADE
};

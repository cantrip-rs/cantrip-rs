use cantrip_api::*;
use cantrip_mechanics::{lands, regenerate, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(
                sacrifice(1, targets::filters::land_type::<{ lands::sub(Subtype::Swamp) }>),
                regenerate::target_effect,
                "Sacrifice a Swamp: Regenerate target black creature.",
            )
            .targets(&[targets::creature_of_color::<{ Color::Black as u8 }>()]),
    ],
    ..oracle::HORROR_OF_HORRORS
};

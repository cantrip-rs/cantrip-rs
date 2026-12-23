use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(
            cost("{3}").and(TAP).and(SACRIFICE_THIS),
            effects::destroy_first_target,
            "{3}, {T}, Sacrifice this artifact: Destroy target land.",
        )
        .targets(&[targets::LAND]),
    ],
    ..oracle::ARK_OF_BLIGHT
};

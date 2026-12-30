use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "{T}, Sacrifice this creature: Exile target black creature."
pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(TAP.and(SACRIFICE_THIS), effects::exile_first_target, "{T}, Sacrifice this creature: Exile target black creature.")
            .targets(&[targets::creature_of_color::<{ Color::Black as u8 }>()]),
    ],
    ..oracle::LIGHTBRINGER
};

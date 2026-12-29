use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// Exile target white permanent. (CR 701.13a, 608.2b)
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::permanent_of_color::<{ Color::White as u8 }>()], effects::exile_first_target),
    ..oracle::GLARE_OF_HERESY
};

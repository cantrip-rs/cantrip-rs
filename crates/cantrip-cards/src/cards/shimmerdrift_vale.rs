use cantrip_api::*;
use cantrip_mechanics::lands::{enters_tapped_choosing_a_color, TAP_FOR_THE_CHOSEN_COLOR};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    enters: Some(enters_tapped_choosing_a_color),
    abilities: &[TAP_FOR_THE_CHOSEN_COLOR],
    ..oracle::SHIMMERDRIFT_VALE
};

use cantrip_api::*;
use cantrip_mechanics::triggers::DAY_BECOMES_NIGHT_OR_NIGHT_BECOMES_DAY;
use cantrip_mechanics::{day_night, effects};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    enters: Some(day_night::becomes_day_as_enters),
    abilities: &[triggered(
        DAY_BECOMES_NIGHT_OR_NIGHT_BECOMES_DAY,
        |g, item| effects::draw(g, item, 1),
        "Whenever day becomes night or night becomes day, draw a card.",
    )],
    ..oracle::FIRMAMENT_SAGE
};

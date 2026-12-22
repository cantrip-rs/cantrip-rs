use cantrip_api::*;
use cantrip_mechanics::triggers::DAY_BECOMES_NIGHT_OR_NIGHT_BECOMES_DAY;
use cantrip_mechanics::{day_night, hand};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    enters: Some(day_night::becomes_day_as_enters),
    abilities: &[triggered(
        DAY_BECOMES_NIGHT_OR_NIGHT_BECOMES_DAY,
        |g, item| hand::discard_up_to_then_draw(g, item.controller, item.object, 2),
        "Whenever day becomes night or night becomes day, discard up to two cards, then draw that many cards.",
    )],
    ..oracle::OBSESSIVE_ASTRONOMER
};

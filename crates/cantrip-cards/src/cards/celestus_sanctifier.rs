use cantrip_api::*;
use cantrip_mechanics::triggers::DAY_BECOMES_NIGHT_OR_NIGHT_BECOMES_DAY;
use cantrip_mechanics::{day_night, library};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    enters: Some(day_night::becomes_day_as_enters),
    abilities: &[triggered(
        DAY_BECOMES_NIGHT_OR_NIGHT_BECOMES_DAY,
        library::look_at_top_two_put_one_into_your_graveyard,
        "Whenever day becomes night or night becomes day, look at the top two cards of your library. Put one of them into your graveyard.",
    )],
    ..oracle::CELESTUS_SANCTIFIER
};

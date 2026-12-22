use cantrip_api::*;
use cantrip_mechanics::triggers::DAY_BECOMES_NIGHT_OR_NIGHT_BECOMES_DAY;
use cantrip_mechanics::{day_night, effects};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    enters: Some(day_night::becomes_day_as_enters),
    abilities: &[triggered(
        DAY_BECOMES_NIGHT_OR_NIGHT_BECOMES_DAY,
        effects::damage_each_opponent_n::<1>,
        "Whenever day becomes night or night becomes day, this creature deals 1 damage to each opponent.",
    )],
    ..oracle::BRIMSTONE_VANDAL
};

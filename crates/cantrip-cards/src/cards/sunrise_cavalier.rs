use cantrip_api::*;
use cantrip_mechanics::triggers::DAY_BECOMES_NIGHT_OR_NIGHT_BECOMES_DAY;
use cantrip_mechanics::{day_night, effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    enters: Some(day_night::becomes_day_as_enters),
    abilities: &[triggered(
        DAY_BECOMES_NIGHT_OR_NIGHT_BECOMES_DAY,
        effects::plus_one_counter_on_target,
        "Whenever day becomes night or night becomes day, put a +1/+1 counter on target creature you control.",
    )
    .targets(&[targets::CREATURE_YOU_CONTROL])],
    ..oracle::SUNRISE_CAVALIER
};

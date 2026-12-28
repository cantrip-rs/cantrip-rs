use cantrip_api::*;
use cantrip_mechanics::triggers::DAY_BECOMES_NIGHT_OR_NIGHT_BECOMES_DAY;
use cantrip_mechanics::{choose, day_night, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    enters: Some(day_night::becomes_day_as_enters),
    labels: choose::TAP_OR_UNTAP,
    abilities: &[triggered(
        DAY_BECOMES_NIGHT_OR_NIGHT_BECOMES_DAY,
        choose::may_tap_or_untap_its_target,
        "Whenever day becomes night or night becomes day, you may tap or untap target nonland permanent.",
    )
    .targets(&[targets::NONLAND_PERMANENT])],
    ..oracle::COMPONENT_COLLECTOR
};

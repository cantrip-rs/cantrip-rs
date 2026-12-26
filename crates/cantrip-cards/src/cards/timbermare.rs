use cantrip_api::*;
use cantrip_mechanics::{echo, effects, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        echo!(cost("{5}{G}"), "Echo {5}{G} (At the beginning of your upkeep, if this came under your control since the beginning of your last upkeep, sacrifice it unless you pay its echo cost.)"),
        triggered(triggers::THIS_ENTERS, effects::tap_all_other_creatures, "When this creature enters, tap all other creatures."),
    ],
    ..oracle::TIMBERMARE
};

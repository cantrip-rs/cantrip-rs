use cantrip_api::*;
use cantrip_mechanics::{attractions, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        attractions::roll_to_visit_your_attractions,
        "When this creature enters, roll to visit your Attractions.",
    )],
    ..oracle::LINE_CUTTER
};

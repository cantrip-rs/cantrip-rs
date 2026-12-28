use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    labels: &[
        "Flying",
    ],
    abilities: &[
        triggered(triggers::THIS_ENTERS, effects::destroy_all_tapped_creatures, "When this creature enters, destroy all tapped creatures."),
    ],
    ..oracle::SUNBLAST_ANGEL
};

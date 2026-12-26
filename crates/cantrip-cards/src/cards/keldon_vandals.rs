use cantrip_api::*;
use cantrip_mechanics::{echo, effects, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        echo!(cost("{2}{R}"), "Echo {2}{R} (At the beginning of your upkeep, if this came under your control since the beginning of your last upkeep, sacrifice it unless you pay its echo cost.)"),
        triggered(triggers::THIS_ENTERS, effects::destroy_first_target, "When this creature enters, destroy target artifact.").targets(&[targets::ARTIFACT]),
    ],
    ..oracle::KELDON_VANDALS
};

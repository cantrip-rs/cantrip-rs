use cantrip_api::*;
use cantrip_mechanics::echo;
use cantrip_mechanics::effects;
use cantrip_mechanics::targets;
use cantrip_mechanics::triggers::THIS_ENTERS;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    labels: &[
        "Flying",
    ],
    abilities: &[
        echo!(cost("{2}{B}"), "Echo {2}{B} (At the beginning of your upkeep, if this came under your control since the beginning of your last upkeep, sacrifice it unless you pay its echo cost.)"),
        triggered(THIS_ENTERS, effects::destroy_first_target, "When this creature enters, destroy target nonartifact, nonblack creature.")
            .targets(&[targets::NONARTIFACT_NONBLACK_CREATURE]),
    ],
    ..oracle::BONE_SHREDDER
};

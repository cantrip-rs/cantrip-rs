use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::triggers;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    labels: &[
        "Flying",
    ],
    abilities: &[
        triggered(triggers::THIS_ENTERS, effects::tap_each_creature_opponents_control, "When this creature enters, tap all creatures your opponents control."),
    ],
    ..oracle::SUBJUGATOR_ANGEL
};

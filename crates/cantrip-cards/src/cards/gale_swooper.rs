use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::targets;
use cantrip_mechanics::triggers::THIS_ENTERS;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    labels: &[
        "Flying",
    ],
    abilities: &[
        triggered(THIS_ENTERS, effects::first_target_gains_flying, "When this creature enters, target creature gains flying until end of turn.").targets(&[targets::CREATURE]),
    ],
    ..oracle::GALE_SWOOPER
};

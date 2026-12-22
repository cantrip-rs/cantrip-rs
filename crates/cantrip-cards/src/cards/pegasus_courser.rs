use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::targets;
use cantrip_mechanics::triggers::THIS_ATTACKS;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    labels: &[
        "Flying",
    ],
    abilities: &[
        triggered(
        THIS_ATTACKS,
        effects::first_target_gains_flying,
        "Whenever this creature attacks, another target attacking creature gains flying until end of turn.",
    )
    .targets(&[targets::ANOTHER_ATTACKING_CREATURE]),
    ],
    ..oracle::PEGASUS_COURSER
};

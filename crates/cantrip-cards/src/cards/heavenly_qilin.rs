use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::targets;
use cantrip_mechanics::triggers::THIS_ATTACKS;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    labels: &[
        "Flying (This creature can't be blocked except by creatures with flying or reach.)",
    ],
    abilities: &[
        triggered(
        THIS_ATTACKS,
        effects::first_target_gains_flying,
        "Whenever this creature attacks, another target creature you control gains flying until end of turn.",
    )
    .targets(&[targets::OTHER_CREATURE_YOU_CONTROL]),
    ],
    ..oracle::HEAVENLY_QILIN
};

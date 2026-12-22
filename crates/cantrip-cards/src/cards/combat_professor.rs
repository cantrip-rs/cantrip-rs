use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::targets;
use cantrip_mechanics::triggers::BEGINNING_OF_YOUR_COMBAT;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    labels: &[
        "Flying",
    ],
    abilities: &[
        triggered(
        BEGINNING_OF_YOUR_COMBAT,
        effects::target_creature_gets_and_gains_vigilance::<1, 0>,
        "At the beginning of combat on your turn, target creature you control gets +1/+0 and gains vigilance until end of turn.",
    )
    .targets(&[targets::CREATURE_YOU_CONTROL]),
    ],
    ..oracle::COMBAT_PROFESSOR
};

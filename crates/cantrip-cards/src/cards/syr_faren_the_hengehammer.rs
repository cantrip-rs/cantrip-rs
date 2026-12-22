use cantrip_api::*;
use cantrip_mechanics::effects::target_creature_gets_plus_x_x_for_this_power;
use cantrip_mechanics::targets;
use cantrip_mechanics::triggers::THIS_ATTACKS;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            THIS_ATTACKS,
            target_creature_gets_plus_x_x_for_this_power,
            "Whenever Syr Faren attacks, another target attacking creature gets +X/+X until end of turn, where X is Syr Faren's power.",
        )
        .targets(&[targets::ANOTHER_ATTACKING_CREATURE]),
    ],
    ..oracle::SYR_FAREN_THE_HENGEHAMMER
};

use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers::THIS_ATTACKS};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            THIS_ATTACKS,
            effects::target_creature_gets_plus_x_plus_0_for_this_power,
            "Whenever this creature attacks, target attacking creature gets +X/+0 until end of turn, where X is this creature's power.",
        )
        .targets(&[targets::ATTACKING_CREATURE]),
    ],
    ..oracle::IRON_CRAW_CRUSHER
};

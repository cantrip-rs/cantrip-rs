use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::BEGINNING_OF_YOUR_COMBAT,
        effects::target_creature_gets_plus_x_plus_0_for_this_power,
        "At the beginning of combat on your turn, target creature you control gets +X/+0 until end of turn, where X is this creature's power.",
    )
    .targets(&[targets::CREATURE_YOU_CONTROL])],
    ..oracle::BRAMBLEGUARD_CAPTAIN
};

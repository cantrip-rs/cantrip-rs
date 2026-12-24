use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::targets::{self, filters};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{R}").and(sacrifice(1, filters::artifact)),
        effects::first_target_cant_block_this_turn,
        "{R}, Sacrifice an artifact: Target creature can't block this turn.",
    )
    .targets(&[targets::CREATURE])],
    ..oracle::KRARK_CLAN_OGRE
};

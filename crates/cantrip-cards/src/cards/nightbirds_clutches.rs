use cantrip_api::*;
use cantrip_mechanics::{effects, flashback, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE.between(0, 2)], effects::each_target_cant_block_this_turn),
    ways: &[flashback::way(cost("{3}{R}"), "Flashback {3}{R}")],
    ..oracle::NIGHTBIRDS_CLUTCHES
};

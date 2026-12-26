use cantrip_api::*;
use cantrip_mechanics::{echo, effects, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        echo!(cost("{3}{R}"), "Echo {3}{R} (At the beginning of your upkeep, if this came under your control since the beginning of your last upkeep, sacrifice it unless you pay its echo cost.)"),
        triggered(
            triggers::THIS_ENTERS_OR_LEAVES,
            effects::damage_each_creature_without_flying::<1>,
            "When this creature enters or leaves the battlefield, it deals 1 damage to each creature without flying.",
        ),
    ],
    ..oracle::SUBTERRANEAN_SHAMBLER
};

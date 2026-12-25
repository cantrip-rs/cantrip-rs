use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::triggers::{THIS_DIES, YOUR_UPKEEP};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            YOUR_UPKEEP,
            effects::damage_each_creature_and_player::<1>,
            "At the beginning of your upkeep, this creature deals 1 damage to each creature and each player.",
        ),
        triggered(
            THIS_DIES,
            effects::damage_each_creature_and_player::<1>,
            "When this creature dies, it deals 1 damage to each creature and each player.",
        ),
    ],
    ..oracle::PLAGUE_SPITTER
};

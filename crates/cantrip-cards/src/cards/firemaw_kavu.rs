use cantrip_api::*;
use cantrip_mechanics::{echo, effects, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        echo!(cost("{5}{R}"), "Echo {5}{R} (At the beginning of your upkeep, if this came under your control since the beginning of your last upkeep, sacrifice it unless you pay its echo cost.)"),
        triggered(triggers::THIS_ENTERS, effects::damage_first_target::<2>, "When this creature enters, it deals 2 damage to target creature.")
            .targets(&[targets::CREATURE]),
        triggered(triggers::THIS_LEAVES, effects::damage_first_target::<4>, "When this creature leaves the battlefield, it deals 4 damage to target creature.")
            .targets(&[targets::CREATURE]),
    ],
    ..oracle::FIREMAW_KAVU
};

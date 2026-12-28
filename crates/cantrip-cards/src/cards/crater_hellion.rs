use cantrip_api::*;
use cantrip_mechanics::{echo, effects, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        echo!(cost("{4}{R}{R}"), "Echo {4}{R}{R} (At the beginning of your upkeep, if this came under your control since the beginning of your last upkeep, sacrifice it unless you pay its echo cost.)"),
        triggered(triggers::THIS_ENTERS, effects::damage_each_other_creature::<4>, "When this creature enters, it deals 4 damage to each other creature."),
    ],
    ..oracle::CRATER_HELLION
};

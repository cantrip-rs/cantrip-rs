use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::triggers::THIS_ENTERS;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(THIS_ENTERS, effects::damage_each_opponent_n::<2>, "When this creature enters, it deals 2 damage to each opponent."),
    ],
    ..oracle::STORM_CALLER
};

use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(triggers::THIS_ATTACKS, effects::venture_into_the_dungeon, "Whenever this creature attacks, venture into the dungeon.")],
    ..oracle::PLANAR_ALLY
};

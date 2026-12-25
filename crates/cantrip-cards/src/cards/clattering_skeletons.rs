use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(triggers::THIS_DIES, effects::venture_into_the_dungeon, "When this creature dies, venture into the dungeon.")],
    ..oracle::CLATTERING_SKELETONS
};

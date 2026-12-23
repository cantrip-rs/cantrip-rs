use cantrip_api::*;
use cantrip_mechanics::{effects, history, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(triggers::YOUR_END_STEP, effects::venture_into_the_dungeon, "At the beginning of your end step, if a creature died this turn, venture into the dungeon.").condition(history::a_creature_died_this_turn)],
    ..oracle::ZOMBIE_OGRE
};

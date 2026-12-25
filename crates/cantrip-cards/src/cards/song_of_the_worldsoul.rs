use cantrip_api::*;
use cantrip_mechanics::{populate, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(triggers::YOU_CAST_A_SPELL, populate::populate, "Whenever you cast a spell, populate.")],
    ..oracle::SONG_OF_THE_WORLDSOUL
};

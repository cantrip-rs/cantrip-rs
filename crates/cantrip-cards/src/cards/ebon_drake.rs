use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(triggers::A_PLAYER_CASTS_A_SPELL, effects::you_lose_life::<1>, "Whenever a player casts a spell, you lose 1 life.")],
    ..oracle::EBON_DRAKE
};

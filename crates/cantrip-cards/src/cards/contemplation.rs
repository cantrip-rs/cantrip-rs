use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(triggers::YOU_CAST_A_SPELL, |g, item| effects::gain_life(g, item, 1), "Whenever you cast a spell, you gain 1 life.")],
    ..oracle::CONTEMPLATION
};

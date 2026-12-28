use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::SPELL_CAST, triggers::an_opponent_casts_a_spell),
        effects::that_player_mills::<2>,
        "Whenever an opponent casts a spell, that player mills two cards.",
    )],
    ..oracle::MEMORY_EROSION
};

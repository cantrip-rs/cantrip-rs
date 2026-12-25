use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::SPELL_CAST, triggers::an_opponent_casts_a_spell_of_color::<{ Color::Red as u8 }>),
        |g, item| effects::gain_life(g, item, 2),
        "Whenever an opponent casts a red spell, you gain 2 life.",
    )],
    ..oracle::WARMTH
};

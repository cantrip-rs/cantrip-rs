use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::SPELL_CAST, triggers::an_opponent_casts_a_spell_of_color::<{ Color::Green as u8 }>),
        |g, item| effects::draw(g, item, 1),
        "Whenever an opponent casts a green spell, you draw a card.",
    )],
    ..oracle::INSIGHT
};

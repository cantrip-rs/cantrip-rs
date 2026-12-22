use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::SPELL_CAST, triggers::an_opponent_casts_a_noncreature_spell),
        effects::that_player_loses_life_you_gain_life::<2>,
        "Whenever an opponent casts a noncreature spell, that player loses 2 life and you gain 2 life.",
    )],
    ..oracle::KAMBAL_CONSUL_OF_ALLOCATION
};

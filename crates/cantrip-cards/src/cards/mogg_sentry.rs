use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::SPELL_CAST, triggers::an_opponent_casts_a_spell),
        effects::this_gets::<2, 2>,
        "Whenever an opponent casts a spell, this creature gets +2/+2 until end of turn.",
    )],
    ..oracle::MOGG_SENTRY
};

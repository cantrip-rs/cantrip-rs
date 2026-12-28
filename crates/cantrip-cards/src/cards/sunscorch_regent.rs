use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::SPELL_CAST, triggers::an_opponent_casts_a_spell),
        effects::plus_one_counter_on_this_and_gain_a_life,
        "Whenever an opponent casts a spell, put a +1/+1 counter on this creature and you gain 1 life.",
    )],
    ..oracle::SUNSCORCH_REGENT
};

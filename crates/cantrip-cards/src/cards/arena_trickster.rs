use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::FIRST_SPELL_YOU_CAST_DURING_AN_OPPONENTS_TURN,
        effects::plus_one_counter_on_this,
        "Whenever you cast your first spell during each opponent's turn, put a +1/+1 counter on this creature.",
    )],
    ..oracle::ARENA_TRICKSTER
};

use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::A_PLAYER_CASTS_A_SPELL,
        effects::plus_one_counter_on_this,
        "Whenever a player casts a spell, put a +1/+1 counter on this creature.",
    )],
    ..oracle::MANAGORGER_HYDRA
};

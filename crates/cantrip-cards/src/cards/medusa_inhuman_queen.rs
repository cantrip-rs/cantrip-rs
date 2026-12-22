use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::triggers;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::A_PLAYER_CASTS_A_NONCREATURE_SPELL,
            effects::plus_one_counter_on_this,
            "Whenever a player casts a noncreature spell, put a +1/+1 counter on Medusa.",
        ),
    ],
    ..oracle::MEDUSA_INHUMAN_QUEEN
};

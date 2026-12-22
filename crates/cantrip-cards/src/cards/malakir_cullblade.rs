use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::triggers::CREATURE_AN_OPPONENT_CONTROLS_DIES;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            CREATURE_AN_OPPONENT_CONTROLS_DIES,
            effects::plus_one_counter_on_this,
            "Whenever a creature an opponent controls dies, put a +1/+1 counter on this creature.",
        ),
    ],
    ..oracle::MALAKIR_CULLBLADE
};

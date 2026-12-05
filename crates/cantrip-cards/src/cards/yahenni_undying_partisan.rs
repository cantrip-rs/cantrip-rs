use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::{targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::CREATURE_AN_OPPONENT_CONTROLS_DIES,
            effects::plus_one_counter_on_this,
            "Whenever a creature an opponent controls dies, put a +1/+1 counter on Yahenni.",
        ),
        ability(
            sacrifice(1, targets::filters::another_creature),
            effects::this_gains_indestructible,
            "Sacrifice another creature: Yahenni gains indestructible until end of turn.",
        ),
    ],
    ..oracle::YAHENNI_UNDYING_PARTISAN
};

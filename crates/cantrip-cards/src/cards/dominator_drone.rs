use cantrip_api::*;
use cantrip_mechanics::{devoid, effects, ingest, statics, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    colors: devoid::COLORS,
    abilities: &[
        ingest::TRIGGER,
        triggered(triggers::THIS_ENTERS, effects::each_opponent_loses_2_life, "When this creature enters, if you control another colorless creature, each opponent loses 2 life.")
            .condition(statics::you_control_another_colorless_creature),
    ],
    ..oracle::DOMINATOR_DRONE
};

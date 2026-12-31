use cantrip_api::*;
use cantrip_mechanics::{lands::sub, opponent_gains_life::EACH_OTHER_PLAYER_GAINS_LIFE, statics};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    ways: &[way(part(&EACH_OTHER_PLAYER_GAINS_LIFE, 5), ZoneKind::Hand, "Have each other player gain 5 life")
        .condition(statics::you_control_a::<{ sub(Subtype::Forest) }>)],
    ..oracle::SKYSHROUD_CUTTER
};

use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{U/P}"),
        effects::this_cant_be_blocked_this_turn,
        "{U/P}: This creature can't be blocked this turn.",
    )],
    ..oracle::TRESPASSING_SOULEATER
};

use cantrip_api::*;
use cantrip_mechanics::{counters, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(TAP, counters::give_target_another_of_each_kind, "{T}: For each kind of counter on target permanent or player, give that permanent or player another counter of that kind. Activate only as a sorcery.")
        .targets(&[targets::PERMANENT_OR_PLAYER])
        .sorcery_speed()],
    ..oracle::POWERFUL_BROKER
};

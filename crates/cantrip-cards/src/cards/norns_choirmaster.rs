use cantrip_api::*;
use cantrip_mechanics::{effects, triggers::COMMANDER_YOU_CONTROL_ENTERS_OR_ATTACKS};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(COMMANDER_YOU_CONTROL_ENTERS_OR_ATTACKS, effects::proliferate, "Whenever a commander you control enters or attacks, proliferate.")],
    ..oracle::NORNS_CHOIRMASTER
};

use cantrip_api::*;
use cantrip_mechanics::{effects::may_gain_1_life, triggers::a_land_enters};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(when_asked(EventMask::ZONE_CHANGE, a_land_enters), may_gain_1_life, "Whenever a land enters, you may gain 1 life.")],
    ..oracle::LIFEGIFT
};

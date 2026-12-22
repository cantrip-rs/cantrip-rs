use cantrip_api::*;
use cantrip_mechanics::suspend;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[suspend::ability(mana("{1}{U}"), "Suspend 4\u{2014}{1}{U}")],
    suspend: Some(SuspendDef { count: 4, cost: mana("{1}{U}") }),
    ..oracle::ERRANT_EPHEMERON
};

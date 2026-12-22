use cantrip_api::*;
use cantrip_mechanics::suspend;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[suspend::ability(mana("{B}"), "Suspend 5\u{2014}{B}")],
    suspend: Some(SuspendDef { count: 5, cost: mana("{B}") }),
    ..oracle::CORPULENT_CORPSE
};

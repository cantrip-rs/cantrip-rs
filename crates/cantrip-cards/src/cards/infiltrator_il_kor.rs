use cantrip_api::*;
use cantrip_mechanics::suspend;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[suspend::ability(mana("{1}{U}"), "Suspend 2\u{2014}{1}{U}")],
    suspend: Some(SuspendDef { count: 2, cost: mana("{1}{U}") }),
    ..oracle::INFILTRATOR_IL_KOR
};

use cantrip_api::*;
use cantrip_mechanics::suspend;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[suspend::ability(mana("{G}"), "Suspend 5\u{2014}{G}")],
    suspend: Some(SuspendDef { count: 5, cost: mana("{G}") }),
    ..oracle::DURKWOOD_BALOTH
};

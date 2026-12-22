use cantrip_api::*;
use cantrip_mechanics::suspend;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[suspend::ability(mana("{R}"), "Suspend 4\u{2014}{R}")],
    suspend: Some(SuspendDef { count: 4, cost: mana("{R}") }),
    ..oracle::KELDON_HALBERDIER
};

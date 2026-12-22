use cantrip_api::*;
use cantrip_mechanics::{effects, suspend};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(cost("{U}"), effects::this_gets::<1, 0>, "{U}: This creature gets +1/+0 until end of turn."),
        suspend::ability(mana("{U}"), "Suspend 4\u{2014}{U}"),
    ],
    suspend: Some(SuspendDef { count: 4, cost: mana("{U}") }),
    ..oracle::VISCERID_DEEPWALKER
};

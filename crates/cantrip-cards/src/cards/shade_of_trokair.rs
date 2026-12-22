use cantrip_api::*;
use cantrip_mechanics::{effects, suspend};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(cost("{W}"), effects::this_gets::<1, 1>, "{W}: This creature gets +1/+1 until end of turn."),
        suspend::ability(mana("{W}"), "Suspend 3\u{2014}{W}"),
    ],
    suspend: Some(SuspendDef { count: 3, cost: mana("{W}") }),
    ..oracle::SHADE_OF_TROKAIR
};

use cantrip_api::*;
use cantrip_mechanics::{effects, escape};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{2}{R}"), effects::pump_self::<2, 0>, "{2}{R}: This creature gets +2/+0 until end of turn.")],
    ways: &[escape::way(mana("{2}{R}{R}"), 3, "Escape—{2}{R}{R}, Exile three other cards from your graveyard")],
    enters: Some(escape::escapes_with::<1>),
    ..oracle::PHOENIX_OF_ASH
};

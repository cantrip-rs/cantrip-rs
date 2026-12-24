use cantrip_api::*;
use cantrip_mechanics::{afflict, effects};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        afflict::trigger::<2>("Afflict 2 (Whenever this creature becomes blocked, defending player loses 2 life.)"),
        ability(cost("{1}{R}"), effects::this_gets::<1, 0>, "{1}{R}: This creature gets +1/+0 until end of turn."),
    ],
    ..oracle::FRONTLINE_DEVASTATOR
};

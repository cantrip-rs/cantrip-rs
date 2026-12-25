use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(triggers::CREATURE_DIES, effects::this_gets::<2, 2>, "Whenever a creature dies, this creature gets +2/+2 until end of turn.")],
    ..oracle::GRISTLE_GRINNER
};

use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::LAND_PUT_INTO_A_GRAVEYARD_FROM_THE_BATTLEFIELD,
        effects::this_gets::<1, 0>,
        "Whenever a land is put into a graveyard from the battlefield, this creature gets +1/+0 until end of turn.",
    )],
    ..oracle::AKKI_RAIDER
};

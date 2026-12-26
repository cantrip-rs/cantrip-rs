use cantrip_api::*;
use cantrip_mechanics::{tokens, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::NONTOKEN_CREATURE_PUT_INTO_YOUR_GRAVEYARD_FROM_THE_BATTLEFIELD,
        tokens::create_a_white_flying_spirit,
        "Whenever a nontoken creature is put into your graveyard from the battlefield, create a 1/1 white Spirit creature token with flying.",
    )],
    ..oracle::FIELD_OF_SOULS
};

pub static EXTRA: &[&CardDef] = &[&tokens::WHITE_FLYING_SPIRIT];

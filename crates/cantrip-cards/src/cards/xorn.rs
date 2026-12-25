use cantrip_api::*;
use cantrip_mechanics::replacements::{plus_a_treasure, treasure_tokens_under_your_control};
use cantrip_mechanics::tokens::TREASURE;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    replacements: &[plus_tokens(
        treasure_tokens_under_your_control,
        plus_a_treasure,
        "creates those tokens plus an additional Treasure token instead",
    )],
    ..oracle::XORN
};

pub static EXTRA: &[&CardDef] = &[&TREASURE];

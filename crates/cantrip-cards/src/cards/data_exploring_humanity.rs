use cantrip_api::*;
use cantrip_mechanics::{discover, seek_out::seek_out};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[seek_out(
        discover::discover_n::<4>,
        &[],
        "Seek out \u{2014} Whenever you draw your second card each turn, discover 4.",
    )],
    ..oracle::DATA_EXPLORING_HUMANITY
};

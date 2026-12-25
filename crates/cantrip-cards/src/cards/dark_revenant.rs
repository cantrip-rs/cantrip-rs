use cantrip_api::*;
use cantrip_mechanics::{library, triggers::THIS_DIES};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_DIES,
        |g, item| library::put_what_this_became_into_library(g, item, LibraryPlace::Top).map(drop),
        "When this creature dies, put it on top of its owner's library.",
    )],
    ..oracle::DARK_REVENANT
};

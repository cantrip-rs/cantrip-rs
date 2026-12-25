use cantrip_api::*;
use cantrip_mechanics::{library, triggers::THIS_DIES};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_DIES,
        |g, item| library::put_what_this_became_into_library(g, item, LibraryPlace::ShuffledIn).map(drop),
        "When this creature dies, shuffle it into its owner's library.",
    )],
    ..oracle::ALABASTER_DRAGON
};

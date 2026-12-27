use cantrip_api::*;
use cantrip_mechanics::{lands, triggers};
use cantrip_oracle as oracle;

/// "When this creature enters, you may search your library for a basic land card, reveal it, then shuffle and put that card on top"
/// (CR 701.23): `lands::may_search_basic_land_to_top`, as Loam Larva prints it. Toxic 1 is the core's, read from the card's JSON.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        |g, item| lands::may_search_basic_land_to_top(g, item.controller, item.object),
        "When this creature enters, you may search your library for a basic land card, reveal it, then shuffle and put that card on top.",
    )],
    ..oracle::DUNE_MOVER
};

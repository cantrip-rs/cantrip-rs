use cantrip_api::*;
use cantrip_mechanics::lands::may_fetch_basic;
use cantrip_mechanics::triggers;
use cantrip_oracle as oracle;

/// "When this creature dies, you may search your library for a basic land card, put it onto the battlefield tapped, then
/// shuffle": the shared basic-land search, asked first (CR 701.23); the land is any basic, of any colour.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_DIES,
        |g, item| may_fetch_basic(g, item.controller, item.object, true),
        "When this creature dies, you may search your library for a basic land card, put it onto the battlefield tapped, then shuffle.",
    )],
    ..oracle::VIRIDIAN_EMISSARY
};

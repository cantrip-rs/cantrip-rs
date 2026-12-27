use cantrip_api::*;
use cantrip_mechanics::{flashback, lands};
use cantrip_oracle as oracle;

/// "Search your library for a basic land card, put that card onto the battlefield tapped, then shuffle" (CR 701.23).
/// Flashback {4}{G} casts it from the graveyard, and it is exiled afterwards (CR 702.34a).
pub static CARD: CardDef = CardDef {
    spell: spell(&[], |g, item| lands::search_basic_land_to_battlefield(g, item.controller, item.object, true)),
    ways: &[flashback::way(cost("{4}{G}"), "Flashback {4}{G}")],
    ..oracle::DEEP_RECONNAISSANCE
};

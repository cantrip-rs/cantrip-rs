use cantrip_api::*;
use cantrip_mechanics::{library, triggers};
use cantrip_oracle as oracle;

/// Islandwalk is the keyword in the card's data (CR 702.14), so it needs no code here.
///
/// "When this creature enters, you may search your library for a Merfolk card, reveal it, then shuffle and put that card on top."
/// (CR 701.23, CR 603.6a): `library::may_search_for_a_merfolk_card_to_top`, shared with Forerunner of the Heralds.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        library::may_search_for_a_merfolk_card_to_top,
        "When this creature enters, you may search your library for a Merfolk card, reveal it, then shuffle and put that card on top.",
    )],
    ..oracle::MERROW_HARBINGER
};

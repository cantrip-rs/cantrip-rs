use cantrip_api::*;
use cantrip_mechanics::replacements::EXILE_INSTEAD_OF_GRAVEYARD;
use cantrip_mechanics::{disturb, effects, triggers};
use cantrip_oracle as oracle;

/// "Whenever this creature attacks, draw a card, then discard a card." (CR 701.9, 121.1): the shared loot, on the back face.
pub static BACK: CardDef = CardDef {
    abilities: &[triggered(triggers::THIS_ATTACKS, effects::loot, "Whenever this creature attacks, draw a card, then discard a card.")],
    replacements: &[EXILE_INSTEAD_OF_GRAVEYARD],
    ..oracle::ARCHIVE_HAUNT
};

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(triggers::THIS_ENTERS, effects::loot, "When this creature enters, draw a card, then discard a card.")],
    ways: &[disturb::way(cost("{3}{U}"), "Disturb {3}{U}")],
    back: Some(&BACK),
    ..oracle::OVERWHELMED_ARCHIVIST
};

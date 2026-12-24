use cantrip_api::*;
use cantrip_mechanics::disturb;
use cantrip_mechanics::replacements::EXILE_INSTEAD_OF_GRAVEYARD;
use cantrip_oracle as oracle;

/// Flying on the back face is a keyword in the card data; only the exile replacement is written here.
pub static BACK: CardDef = CardDef {
    replacements: &[EXILE_INSTEAD_OF_GRAVEYARD],
    ..oracle::WAILDRIFTER
};

pub static CARD: CardDef = CardDef {
    ways: &[disturb::way(cost("{4}{U}"), "Disturb {4}{U}")],
    back: Some(&BACK),
    ..oracle::GALEDRIFTER
};

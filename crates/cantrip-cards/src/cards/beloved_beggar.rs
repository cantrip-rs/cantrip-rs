use cantrip_api::*;
use cantrip_mechanics::disturb;
use cantrip_mechanics::replacements::EXILE_INSTEAD_OF_GRAVEYARD;
use cantrip_oracle as oracle;

/// Flying and vigilance on the back face are keywords in the card data; only the exile replacement is written here.
pub static BACK: CardDef = CardDef {
    replacements: &[EXILE_INSTEAD_OF_GRAVEYARD],
    ..oracle::GENEROUS_SOUL
};

pub static CARD: CardDef = CardDef {
    ways: &[disturb::way(cost("{4}{W}{W}"), "Disturb {4}{W}{W}")],
    back: Some(&BACK),
    ..oracle::BELOVED_BEGGAR
};

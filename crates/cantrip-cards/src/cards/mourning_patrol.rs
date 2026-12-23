use cantrip_api::*;
use cantrip_mechanics::disturb;
use cantrip_mechanics::replacements::EXILE_INSTEAD_OF_GRAVEYARD;
use cantrip_oracle as oracle;

/// Flying and vigilance on the back face are keywords in the card data; only the exile replacement is written here.
pub static BACK: CardDef = CardDef {
    replacements: &[EXILE_INSTEAD_OF_GRAVEYARD],
    ..oracle::MORNING_APPARITION
};

pub static CARD: CardDef = CardDef {
    ways: &[disturb::way(cost("{3}{W}"), "Disturb {3}{W}")],
    back: Some(&BACK),
    ..oracle::MOURNING_PATROL
};

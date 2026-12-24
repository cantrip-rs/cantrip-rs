use cantrip_api::*;
use cantrip_mechanics::disturb;
use cantrip_mechanics::replacements::EXILE_INSTEAD_OF_GRAVEYARD;
use cantrip_oracle as oracle;

/// The back face's flying is its keyword in the card data; only the exile replacement is written here.
pub static BACK: CardDef = CardDef {
    replacements: &[EXILE_INSTEAD_OF_GRAVEYARD],
    ..oracle::HOOK_HAUNT_DRIFTER
};

pub static CARD: CardDef = CardDef {
    ways: &[disturb::way(cost("{1}{U}"), "Disturb {1}{U}")],
    back: Some(&BACK),
    ..oracle::BAITHOOK_ANGLER
};

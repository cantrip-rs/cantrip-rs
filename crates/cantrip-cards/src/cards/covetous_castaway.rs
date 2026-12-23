use cantrip_api::*;
use cantrip_mechanics::replacements::EXILE_INSTEAD_OF_GRAVEYARD;
use cantrip_mechanics::{disturb, effects, library, targets, triggers};
use cantrip_oracle as oracle;

pub static BACK: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        |g, item| library::may_shuffle_targets_into_your_library(g, item, 0),
        "When this creature enters, you may shuffle up to three target cards from your graveyard into your library.",
    )
    .targets(&[up_to(3, targets::any_card_in_your_graveyard)])],
    replacements: &[EXILE_INSTEAD_OF_GRAVEYARD],
    ..oracle::GHOSTLY_CASTIGATOR
};

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(triggers::THIS_DIES, effects::you_mill::<3>, "When this creature dies, mill three cards.")],
    ways: &[disturb::way(cost("{3}{U}{U}"), "Disturb {3}{U}{U}")],
    back: Some(&BACK),
    ..oracle::COVETOUS_CASTAWAY
};

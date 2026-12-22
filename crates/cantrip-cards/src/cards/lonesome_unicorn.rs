use cantrip_api::*;
use cantrip_mechanics::tokens;
use cantrip_oracle as oracle;

/// The Adventure, Rider in Need: "Create a 2/2 white Knight creature token with vigilance."
pub static RIDER_IN_NEED: CardDef = CardDef {
    spell: spell(&[], |g, item| tokens::create(g, item.controller, &tokens::KNIGHT, 1).map(|_| ())),
    ..oracle::RIDER_IN_NEED
};

/// Vigilance is a keyword from the content JSON; the card has no text of its own.
pub static CARD: CardDef = CardDef {
    adventure: Some(&RIDER_IN_NEED),
    ..oracle::LONESOME_UNICORN
};

pub static EXTRA: &[&CardDef] = &[&RIDER_IN_NEED, &tokens::KNIGHT];

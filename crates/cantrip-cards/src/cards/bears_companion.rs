use cantrip_api::*;
use cantrip_mechanics::tokens;
use cantrip_mechanics::triggers;
use cantrip_oracle as oracle;

/// A 4/4 green Bear creature token (CR 111.4, 205.3m).
pub static BEAR: CardDef = CardDef {
    colors: Some(ColorSet::of(Color::Green)),
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(4),
    toughness: Some(4),
    ..token!(Bear)
};

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::THIS_ENTERS, |g, item| tokens::create(g, item.controller, &BEAR, 1).map(drop), "When this creature enters, create a 4/4 green Bear creature token."),
    ],
    ..oracle::BEARS_COMPANION
};

pub static EXTRA: &[&CardDef] = &[&BEAR];

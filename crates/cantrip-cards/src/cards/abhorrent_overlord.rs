use cantrip_api::*;
use cantrip_mechanics::{effects, tokens, triggers};
use cantrip_oracle as oracle;

/// The 1/1 black Harpy creature token with flying (CR 111.4).
pub static HARPY: CardDef = CardDef {
    colors: Some(ColorSet::of(Color::Black)),
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(1),
    toughness: Some(1),
    keywords: Keywords::of(&[Keyword::Flying]),
    text: "Flying",
    ..token!(Harpy)
};

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ENTERS,
            |g, item| tokens::create_tokens_equal_to_devotion(g, item, Color::Black, &HARPY),
            "When this creature enters, create a number of 1/1 black Harpy creature tokens with flying equal to your devotion to black.",
        ),
        triggered(triggers::YOUR_UPKEEP, effects::sacrifice_a_creature, "At the beginning of your upkeep, sacrifice a creature."),
    ],
    ..oracle::ABHORRENT_OVERLORD
};

pub static EXTRA: &[&CardDef] = &[&HARPY];

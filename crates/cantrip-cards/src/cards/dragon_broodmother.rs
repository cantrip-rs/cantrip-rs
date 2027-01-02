use cantrip_api::*;
use cantrip_mechanics::{devour, tokens, triggers};
use cantrip_oracle as oracle;

/// The 1/1 red and green Dragon creature token with flying and devour 2 (CR 111.4, 702.82a).
pub static DRAGON: CardDef = CardDef {
    colors: Some(ColorSet(ColorSet::of(Color::Red).0 | ColorSet::of(Color::Green).0)),
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(1),
    toughness: Some(1),
    keywords: Keywords::of(&[Keyword::Flying]),
    enters: Some(devour::creatures::<2>),
    text: "Flying\nDevour 2",
    ..token!(Dragon)
};

/// "Create a 1/1 red and green Dragon creature token with flying and devour 2." (CR 111.1, 701.7a)
fn create_a_devouring_dragon(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &DRAGON, 1).map(drop)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::EACH_UPKEEP,
        create_a_devouring_dragon,
        "At the beginning of each upkeep, create a 1/1 red and green Dragon creature token with flying and devour 2.",
    )],
    ..oracle::DRAGON_BROODMOTHER
};

pub static EXTRA: &[&CardDef] = &[&DRAGON];

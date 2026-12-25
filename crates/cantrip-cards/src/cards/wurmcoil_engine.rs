use cantrip_api::*;
use cantrip_mechanics::{tokens, triggers::THIS_DIES};
use cantrip_oracle as oracle;

/// The 3/3 colorless Phyrexian Wurm artifact creature token with deathtouch (CR 111.4, 702.2).
pub static DEATHTOUCH_WURM: CardDef = CardDef {
    colors: Some(ColorSet::NONE),
    types: TypeSet::of(&[CardType::Artifact, CardType::Creature]),
    power: Some(3),
    toughness: Some(3),
    keywords: Keywords::of(&[Keyword::Deathtouch]),
    text: "Deathtouch",
    ..token!(Phyrexian Wurm)
};

/// The 3/3 colorless Phyrexian Wurm artifact creature token with lifelink (CR 111.4, 702.15).
pub static LIFELINK_WURM: CardDef = CardDef {
    colors: Some(ColorSet::NONE),
    types: TypeSet::of(&[CardType::Artifact, CardType::Creature]),
    power: Some(3),
    toughness: Some(3),
    keywords: Keywords::of(&[Keyword::Lifelink]),
    text: "Lifelink",
    ..token!(Phyrexian Wurm)
};

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_DIES,
        |g, item| tokens::create_one_of_each(g, item, &[&DEATHTOUCH_WURM, &LIFELINK_WURM]),
        "When this creature dies, create a 3/3 colorless Phyrexian Wurm artifact creature token with deathtouch and a 3/3 colorless Phyrexian Wurm artifact creature token with lifelink.",
    )],
    ..oracle::WURMCOIL_ENGINE
};

pub static EXTRA: &[&CardDef] = &[&DEATHTOUCH_WURM, &LIFELINK_WURM];

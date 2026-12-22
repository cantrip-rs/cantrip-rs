use cantrip_api::*;
use cantrip_mechanics::tokens;
use cantrip_oracle as oracle;

/// The Adventure, Bathe in Gold: "Create a Treasure token." (CR 716)
pub static BATHE_IN_GOLD_CARD: CardDef = CardDef {
    spell: spell(&[], tokens::create_a_treasure),
    ..oracle::BATHE_IN_GOLD
};

/// "This creature can't block." (CR 509.1b). Flying is listed here too, since this list replaces the JSON's keywords.
pub static CARD: CardDef = CardDef {
    keywords: Keywords::of(&[Keyword::Flying, Keyword::CantBlock]),
    adventure: Some(&BATHE_IN_GOLD_CARD),
    ..oracle::YOUNG_RED_DRAGON
};

pub static EXTRA: &[&CardDef] = &[&BATHE_IN_GOLD_CARD, &tokens::TREASURE];

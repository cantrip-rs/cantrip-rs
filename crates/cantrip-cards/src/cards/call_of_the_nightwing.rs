use cantrip_api::*;
use cantrip_mechanics::{cipher, tokens};
use cantrip_oracle as oracle;

/// The 1/1 blue and black Horror creature token with flying that the spell makes (CR 111.4).
pub static HORROR_1_1_BLUE_BLACK: CardDef = CardDef {
    colors: Some(ColorSet(ColorSet::of(Color::Blue).0 | ColorSet::of(Color::Black).0)),
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(1),
    toughness: Some(1),
    keywords: Keywords::of(&[Keyword::Flying]),
    text: "Flying",
    ..token!(Horror)
};

/// "Create a 1/1 blue and black Horror creature token with flying. Cipher" (CR 111.1, 702.99a): the token, then the encoding.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &HORROR_1_1_BLUE_BLACK, 1)?;
    cipher::encode(g, item)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], effect),
    statics: &[cipher::STATIC],
    delayed: &[cipher::TRIGGER],
    ..oracle::CALL_OF_THE_NIGHTWING
};

pub static EXTRA: &[&CardDef] = &[&HORROR_1_1_BLUE_BLACK];

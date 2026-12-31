use cantrip_api::*;
use cantrip_mechanics::{storm, tokens, triggers};
use cantrip_oracle as oracle;

/// The 4/4 red Dragon Elemental creature token with flying and prowess (CR 111.4, 702.9, 702.108a). Eris, Roar of the Storm
/// makes it too.
pub static DRAGON_ELEMENTAL: CardDef = CardDef {
    colors: Some(ColorSet::of(Color::Red)),
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(4),
    toughness: Some(4),
    keywords: Keywords::of(&[Keyword::Flying]),
    abilities: &[triggers::PROWESS],
    text: "Flying\nProwess",
    ..token!(Dragon Elemental)
};

/// "Create a 4/4 red Dragon Elemental creature token with flying and prowess" (CR 111.1). Storm (CR 702.40a) copies the spell for each
/// spell cast before it this turn, and each copy makes a token. Eris, Roar of the Storm's trigger does the same.
pub fn create_dragon(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &DRAGON_ELEMENTAL, 1)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], create_dragon),
    abilities: &[storm::trigger("Storm (When you cast this spell, copy it for each spell cast before it this turn.)")],
    ..oracle::ELEMENTAL_ERUPTION
};

pub static EXTRA: &[&CardDef] = &[&DRAGON_ELEMENTAL];

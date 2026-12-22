use cantrip_api::*;
use cantrip_mechanics::tokens;
use cantrip_oracle as oracle;

/// The 5/5 blue and red Elemental creature token with flying that Call the Skybreaker makes (CR 111.1, 702.9a).
pub static ELEMENTAL_5_5_BLUE_RED: CardDef = CardDef {
    colors: Some(ColorSet(ColorSet::of(Color::Blue).0 | ColorSet::of(Color::Red).0)),
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(5),
    toughness: Some(5),
    keywords: Keywords::of(&[Keyword::Flying]),
    text: "Flying",
    ..token!(Elemental)
};

/// "Create a 5/5 blue and red Elemental creature token with flying" (CR 111.1).
fn create_elemental_5_5_blue_red(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &ELEMENTAL_5_5_BLUE_RED, 1)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    keywords: Keywords::of(&[Keyword::Retrace]),
    spell: spell(&[], create_elemental_5_5_blue_red),
    ..oracle::CALL_THE_SKYBREAKER
};

pub static EXTRA: &[&CardDef] = &[&ELEMENTAL_5_5_BLUE_RED];

use cantrip_api::*;
use cantrip_mechanics::{tokens, triggers};
use cantrip_oracle as oracle;

/// The 1/1 blue Bird Illusion creature token with flying (CR 111.4, 702.9).
pub static BIRD_ILLUSION: CardDef = CardDef {
    colors: Some(ColorSet::of(Color::Blue)),
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(1),
    toughness: Some(1),
    keywords: Keywords::of(&[Keyword::Flying]),
    ..token!(Bird Illusion)
};

/// "Create a 1/1 blue Bird Illusion creature token with flying." (CR 111.1).
fn create_a_bird_illusion(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &BIRD_ILLUSION, 1)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::INSTANT_OR_SORCERY_YOU_CAST,
        create_a_bird_illusion,
        "Whenever you cast an instant or sorcery spell, create a 1/1 blue Bird Illusion creature token with flying.",
    )],
    ..oracle::MURMURING_MYSTIC
};

pub static EXTRA: &[&CardDef] = &[&BIRD_ILLUSION];

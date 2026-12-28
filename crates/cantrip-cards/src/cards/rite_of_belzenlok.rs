use cantrip_api::*;
use cantrip_mechanics::{effects, tokens, triggers};
use cantrip_oracle as oracle;

/// The 0/1 black Cleric creature token (CR 111.4).
pub static CLERIC: CardDef = CardDef {
    colors: Some(ColorSet::of(Color::Black)),
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(0),
    toughness: Some(1),
    ..token!(Cleric)
};

/// The 6/6 black Demon creature token with flying, trample and the upkeep ability chapter III gives it (CR 111.4).
pub static DEMON: CardDef = CardDef {
    colors: Some(ColorSet::of(Color::Black)),
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(6),
    toughness: Some(6),
    keywords: Keywords::of(&[Keyword::Flying, Keyword::Trample]),
    text: "Flying, trample\nAt the beginning of your upkeep, sacrifice another creature. If you can't, this token deals 6 damage to you.",
    abilities: &[triggered(
        triggers::YOUR_UPKEEP,
        effects::sacrifice_another_creature_or_be_dealt::<6>,
        "At the beginning of your upkeep, sacrifice another creature. If you can't, this token deals 6 damage to you.",
    )],
    ..token!(Demon)
};

/// Chapters I and II: "Create two 0/1 black Cleric creature tokens" (CR 111.1), both at once.
fn create_two_clerics(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &CLERIC, 2)?;
    Ok(())
}

fn create_a_demon(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &DEMON, 1)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        chapter(1, create_two_clerics, "I \u{2014} Create two 0/1 black Cleric creature tokens."),
        chapter(2, create_two_clerics, "II \u{2014} Create two 0/1 black Cleric creature tokens."),
        chapter(
            3,
            create_a_demon,
            "III \u{2014} Create a 6/6 black Demon creature token with flying, trample, and \"At the beginning of your upkeep, sacrifice another creature. If you can't, this token deals 6 damage to you.\"",
        ),
    ],
    ..oracle::RITE_OF_BELZENLOK
};

pub static EXTRA: &[&CardDef] = &[&CLERIC, &DEMON];

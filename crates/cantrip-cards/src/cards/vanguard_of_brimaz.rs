use cantrip_api::*;
use cantrip_mechanics::{tokens, triggers};
use cantrip_oracle as oracle;

/// The 1/1 white Cat Soldier creature token with vigilance (CR 111.4, 702.20).
pub static CAT_SOLDIER: CardDef = CardDef {
    colors: Some(ColorSet::of(Color::White)),
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(1),
    toughness: Some(1),
    keywords: Keywords::of(&[Keyword::Vigilance]),
    text: "Vigilance",
    ..token!(Cat Soldier)
};

/// Heroic: "Whenever you cast a spell that targets this creature, create a 1/1 white Cat Soldier creature token with vigilance."
/// (CR 603.2, 601.2c, 111.1).
fn create_cat_soldier(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &CAT_SOLDIER, 1)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOU_CAST_A_SPELL_THAT_TARGETS_THIS,
        create_cat_soldier,
        "Heroic \u{2014} Whenever you cast a spell that targets this creature, create a 1/1 white Cat Soldier creature token with vigilance.",
    )],
    ..oracle::VANGUARD_OF_BRIMAZ
};

pub static EXTRA: &[&CardDef] = &[&CAT_SOLDIER];

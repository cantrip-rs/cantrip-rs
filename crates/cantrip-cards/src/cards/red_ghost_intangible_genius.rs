use cantrip_api::*;
use cantrip_mechanics::{tokens, triggers};
use cantrip_oracle as oracle;

/// "A 3/3 red Ape Villain creature token with haste" (CR 111.1, 111.4, 702.10). Only this card prints it, so it is defined here.
pub static RED_APE: CardDef = CardDef {
    colors: Some(ColorSet::of(Color::Red)),
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(3),
    toughness: Some(3),
    keywords: Keywords::of(&[Keyword::Haste]),
    text: "Haste",
    ..token!(Ape Villain)
};

/// "Whenever you draw your second card each turn, create a 3/3 red Ape Villain creature token with haste" (CR 603.2, 111.1).
fn create_red_ape(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &RED_APE, 1)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        // Ward {2} (CR 702.21a): the trigger is in cantrip-mechanics; "can't be blocked" is the core keyword in the content JSON.
        triggers::ward::<2>("Ward {2}"),
        triggered(
            triggers::YOU_DRAW_YOUR_SECOND_CARD,
            create_red_ape,
            "Whenever you draw your second card each turn, create a 3/3 red Ape Villain creature token with haste.",
        ),
    ],
    ..oracle::RED_GHOST_INTANGIBLE_GENIUS
};

pub static EXTRA: &[&CardDef] = &[&RED_APE];

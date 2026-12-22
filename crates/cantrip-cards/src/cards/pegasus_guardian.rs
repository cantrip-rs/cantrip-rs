use cantrip_api::*;
use cantrip_mechanics::{exile_and_return, history, targets, triggers::YOUR_END_STEP, tokens};
use cantrip_oracle as oracle;

/// The 1/1 white Pegasus creature token with flying.
pub static PEGASUS: CardDef = CardDef {
    colors: Some(ColorSet::of(Color::White)),
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(1),
    toughness: Some(1),
    keywords: Keywords::of(&[Keyword::Flying]),
    text: "Flying",
    ..token!(Pegasus)
};

/// "Exile target creature you control, then return that card to the battlefield under its owner's control." It returns as a new
/// object (CR 400.7); a token exiled this way ceases to exist (CR 111.7). Nothing happens if the creature is no longer a legal
/// target (CR 608.2b).
fn rescue_the_foal(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    exile_and_return(g, &[creature])
}

fn create_a_pegasus(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &PEGASUS, 1)?;
    Ok(())
}

/// Flying is the JSON's keyword; this card's list has none of its own, so the core keyword stays.
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            YOUR_END_STEP,
            create_a_pegasus,
            "At the beginning of your end step, if a permanent you controlled left the battlefield this turn, create a 1/1 white Pegasus creature token with flying.",
        )
        .condition(history::disappear),
    ],
    adventure: Some(&RESCUE_THE_FOAL),
    ..oracle::PEGASUS_GUARDIAN
};

/// The Adventure, Rescue the Foal: "Exile target creature you control, then return that card to the battlefield under its owner's control."
pub static RESCUE_THE_FOAL: CardDef = CardDef {
    spell: spell(&[targets::CREATURE_YOU_CONTROL], rescue_the_foal),
    ..oracle::RESCUE_THE_FOAL
};

pub static EXTRA: &[&CardDef] = &[&RESCUE_THE_FOAL, &PEGASUS];

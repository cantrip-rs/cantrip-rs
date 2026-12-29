use cantrip_api::*;
use cantrip_mechanics::{tokens, triggers};
use cantrip_oracle as oracle;

/// "When this token dies, create a 2/2 red Dragon creature token with flying and '{R}: This token gets +1/+0 until end of
/// turn.'" (CR 603.10a): the controller the Egg had as it died. Dragon Egg prints the same trigger, so the 2/2 Dragon it makes
/// is defined there and shared.
fn create_a_dragon(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &super::dragon_egg::DRAGON, 1)?;
    Ok(())
}

/// "A 0/2 red Dragon Egg creature token with defender" (CR 111.4) whose death trigger makes the 2/2 Dragon (`dragon_egg::DRAGON`).
/// Only Nesting Dragon makes this Egg exactly, so it is defined here.
pub static EGG: CardDef = CardDef {
    colors: Some(ColorSet::of(Color::Red)),
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(0),
    toughness: Some(2),
    keywords: Keywords::of(&[Keyword::Defender]),
    abilities: &[triggered(
        triggers::THIS_DIES,
        create_a_dragon,
        "When this token dies, create a 2/2 red Dragon creature token with flying and \"{R}: This token gets +1/+0 until end of turn.\"",
    )],
    text: "Defender\nWhen this token dies, create a 2/2 red Dragon creature token with flying and \"{R}: This token gets +1/+0 until end of turn.\"",
    ..token!(Dragon Egg)
};

/// "Create a 0/2 red Dragon Egg creature token with defender" (CR 111.1) under the trigger's controller.
fn create_a_dragon_egg(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &EGG, 1)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::LANDFALL,
        create_a_dragon_egg,
        "Landfall \u{2014} Whenever a land you control enters, create a 0/2 red Dragon Egg creature token with defender and \"When this token dies, create a 2/2 red Dragon creature token with flying and '{R}: This token gets +1/+0 until end of turn.'\"",
    )],
    ..oracle::NESTING_DRAGON
};

pub static EXTRA: &[&CardDef] = &[&EGG, &super::dragon_egg::DRAGON];

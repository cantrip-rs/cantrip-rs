use cantrip_api::*;
use cantrip_mechanics::{tokens, triggers};
use cantrip_oracle as oracle;

/// The 9/9 blue Kraken creature token, the last of the chain (CR 111.4).
pub static KRAKEN: CardDef = CardDef {
    colors: Some(ColorSet::of(Color::Blue)),
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(9),
    toughness: Some(9),
    ..token!(Kraken)
};

/// "When this token dies, create a 9/9 blue Kraken creature token" (CR 111.1): under the controller it had as it died.
fn create_a_kraken(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &KRAKEN, 1)?;
    Ok(())
}

/// The 6/6 blue Whale creature token; when it dies it makes the Kraken.
pub static WHALE: CardDef = CardDef {
    colors: Some(ColorSet::of(Color::Blue)),
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(6),
    toughness: Some(6),
    abilities: &[triggered(
        triggers::THIS_DIES,
        create_a_kraken,
        "When this token dies, create a 9/9 blue Kraken creature token.",
    )],
    text: "When this token dies, create a 9/9 blue Kraken creature token.",
    ..token!(Whale)
};

/// "When this token dies, create a 6/6 blue Whale creature token" (CR 111.1): under the controller it had as it died.
fn create_a_whale(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &WHALE, 1)?;
    Ok(())
}

/// The 3/3 blue Fish creature token; when it dies it makes the Whale.
pub static REEF_FISH: CardDef = CardDef {
    colors: Some(ColorSet::of(Color::Blue)),
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(3),
    toughness: Some(3),
    abilities: &[triggered(
        triggers::THIS_DIES,
        create_a_whale,
        "When this token dies, create a 6/6 blue Whale creature token with \"When this token dies, create a 9/9 blue Kraken creature token.\"",
    )],
    text: "When this token dies, create a 6/6 blue Whale creature token with \"When this token dies, create a 9/9 blue Kraken creature token.\"",
    ..token!(Fish)
};

/// "When this creature dies, create a 3/3 blue Fish creature token" (CR 111.1): under the controller it had as it died.
fn create_a_reef_fish(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &REEF_FISH, 1)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_DIES,
        create_a_reef_fish,
        "When this creature dies, create a 3/3 blue Fish creature token with \"When this token dies, create a 6/6 blue Whale creature token with 'When this token dies, create a 9/9 blue Kraken creature token.'\"",
    )],
    ..oracle::REEF_WORM
};

pub static EXTRA: &[&CardDef] = &[&REEF_FISH, &WHALE, &KRAKEN];

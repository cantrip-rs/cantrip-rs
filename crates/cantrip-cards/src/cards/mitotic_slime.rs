use cantrip_api::*;
use cantrip_mechanics::{tokens, triggers::THIS_DIES};
use cantrip_oracle as oracle;

/// "When this creature dies, create two 2/2 green Ooze creature tokens. They have "When this token dies, create two 1/1 green Ooze
/// creature tokens."" (CR 603.6c, 111.1): two 2/2 Oozes for the controller of the dead creature, each carrying its own dies ability.
fn create_two_oozes(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &OOZE_2_2, 2)?;
    Ok(())
}

/// "When this token dies, create two 1/1 green Ooze creature tokens." (CR 603.6c, 111.1): the controller of the dead token makes two
/// `OOZE_1_1`.
fn create_two_small_oozes(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &OOZE_1_1, 2)?;
    Ok(())
}

/// The 2/2 green Ooze creature token Mitotic Slime makes. It is printed with its own dies ability, which makes `OOZE_1_1`s.
static OOZE_2_2: CardDef = CardDef {
    colors: Some(ColorSet::of(Color::Green)),
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(2),
    toughness: Some(2),
    abilities: &[triggered(THIS_DIES, create_two_small_oozes, "When this token dies, create two 1/1 green Ooze creature tokens.")],
    text: "When this token dies, create two 1/1 green Ooze creature tokens.",
    ..token!(Ooze)
};

/// The 1/1 green Ooze creature token made by an Ooze's dies ability. Mitotic Slime's tokens, and the Oozes they make, use it.
static OOZE_1_1: CardDef = CardDef {
    colors: Some(ColorSet::of(Color::Green)),
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(1),
    toughness: Some(1),
    ..token!(Ooze)
};

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_DIES,
        create_two_oozes,
        "When this creature dies, create two 2/2 green Ooze creature tokens. They have \"When this token dies, create two 1/1 green Ooze creature tokens.\"",
    )],
    ..oracle::MITOTIC_SLIME
};

pub static EXTRA: &[&CardDef] = &[&OOZE_2_2, &OOZE_1_1];

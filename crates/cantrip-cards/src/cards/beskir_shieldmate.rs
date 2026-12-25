use cantrip_api::*;
use cantrip_mechanics::{tokens, triggers};
use cantrip_oracle as oracle;

/// The 1/1 white Human Warrior creature token that Beskir Shieldmate makes when it dies.
pub static HUMAN_WARRIOR: CardDef = CardDef {
    colors: Some(ColorSet::of(Color::White)),
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(1),
    toughness: Some(1),
    ..token!(Human Warrior)
};

/// "When this creature dies, create a 1/1 white Human Warrior creature token."
fn create_a_human_warrior(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &HUMAN_WARRIOR, 1)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_DIES,
        create_a_human_warrior,
        "When this creature dies, create a 1/1 white Human Warrior creature token.",
    )],
    ..oracle::BESKIR_SHIELDMATE
};

pub static EXTRA: &[&CardDef] = &[&HUMAN_WARRIOR];

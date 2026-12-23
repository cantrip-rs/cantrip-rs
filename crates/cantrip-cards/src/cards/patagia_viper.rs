use cantrip_api::*;
use cantrip_mechanics::triggers::THIS_ENTERS;
use cantrip_mechanics::{spent, tokens};
use cantrip_oracle as oracle;

/// The 1/1 green and blue Snake creature token that Patagia Viper makes (CR 111.4).
pub static SNAKE_GREEN_BLUE: CardDef = CardDef {
    colors: Some(ColorSet(ColorSet::of(Color::Green).0 | ColorSet::of(Color::Blue).0)),
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(1),
    toughness: Some(1),
    ..token!(Snake)
};

/// "When this creature enters, create two 1/1 green and blue Snake creature tokens." (CR 111.1, 603.2)
fn two_snakes(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &SNAKE_GREEN_BLUE, 2)?;
    Ok(())
}

pub static EXTRA: &[&CardDef] = &[&SNAKE_GREEN_BLUE];

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            THIS_ENTERS,
            two_snakes,
            "When this creature enters, create two 1/1 green and blue Snake creature tokens.",
        ),
        triggered(
            THIS_ENTERS,
            spent::sacrifice_this_unless_spent::<{ Mana::U as u8 }>,
            "When this creature enters, sacrifice it unless {U} was spent to cast it.",
        ),
    ],
    ..oracle::PATAGIA_VIPER
};

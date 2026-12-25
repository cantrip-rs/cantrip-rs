use cantrip_api::*;
use cantrip_mechanics::{boast, tokens};
use cantrip_oracle as oracle;

/// A 1/1 white Human Warrior creature token (CR 111.4, 205.3m). Usher of the Fallen's boast creates one.
pub static HUMAN_WARRIOR: CardDef = CardDef {
    colors: Some(ColorSet::of(Color::White)),
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(1),
    toughness: Some(1),
    ..token!(Human Warrior)
};

/// "Create a 1/1 white Human Warrior creature token." (CR 111.1)
fn create_a_human_warrior(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &HUMAN_WARRIOR, 1)?;
    Ok(())
}

/// "Boast — {1}{W}: Create a 1/1 white Human Warrior creature token." (Activate only if this creature attacked this turn and only
/// once each turn.) The token is `HUMAN_WARRIOR`; the timing is `boast::ability`.
pub static CARD: CardDef = CardDef {
    abilities: &[boast::ability(
        "Boast \u{2014} {1}{W}: Create a 1/1 white Human Warrior creature token. (Activate only if this creature attacked this turn and only once each turn.)",
        cost("{1}{W}"),
        &[],
        create_a_human_warrior,
    )],
    ..oracle::USHER_OF_THE_FALLEN
};

pub static EXTRA: &[&CardDef] = &[&HUMAN_WARRIOR];

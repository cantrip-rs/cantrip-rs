use cantrip_api::*;
use cantrip_mechanics::{dash, tokens, triggers::THIS_ATTACKS};
use cantrip_oracle as oracle;

/// The 2/1 black Warrior creature token (CR 111.4).
pub static WARRIOR: CardDef = CardDef {
    colors: Some(ColorSet::of(Color::Black)),
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(2),
    toughness: Some(1),
    ..token!(Warrior)
};

/// "Whenever this creature attacks, create a 2/1 black Warrior creature token." (CR 111.1)
fn create_a_warrior(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &WARRIOR, 1)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(THIS_ATTACKS, create_a_warrior, "Whenever this creature attacks, create a 2/1 black Warrior creature token.")],
    statics: &[dash::HASTE],
    ways: &[dash::way(mana("{3}{B}"), "Dash {3}{B}")],
    end_step_riders: dash::RIDERS,
    delayed: &[dash::RETURN],
    ..oracle::MARDU_STRIKE_LEADER
};

pub static EXTRA: &[&CardDef] = &[&WARRIOR];

use cantrip_api::*;
use cantrip_mechanics::{casualty, tokens};
use cantrip_oracle as oracle;

/// The 4/3 black Ogre Warrior creature token (CR 111.1, 111.4). Join the Maestros makes it.
pub static OGRE_WARRIOR: CardDef = CardDef {
    colors: Some(ColorSet::of(Color::Black)),
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(4),
    toughness: Some(3),
    ..token!(Ogre Warrior)
};

/// "Create a 4/3 black Ogre Warrior creature token." Casualty 2 copies the spell (CR 702.153a, 707.10), so each copy makes one more.
fn create_an_ogre_warrior(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &OGRE_WARRIOR, 1)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], create_an_ogre_warrior),
    optional_cost: Some(casualty::optional::<2>()),
    labels: &["Cast without casualty", "Casualty 2: sacrifice a creature with power 2 or greater"],
    abilities: &[casualty::trigger("Casualty 2 (As you cast this spell, you may sacrifice a creature with power 2 or greater. When you do, copy this spell.)")],
    ..oracle::JOIN_THE_MAESTROS
};

pub static EXTRA: &[&CardDef] = &[&OGRE_WARRIOR];

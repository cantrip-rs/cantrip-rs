use cantrip_api::*;
use cantrip_mechanics::{foretell, tokens};
use cantrip_oracle as oracle;

/// The 4/4 white Angel Warrior creature token with flying and vigilance (CR 111.4).
pub static ANGEL_WARRIOR: CardDef = CardDef {
    colors: Some(ColorSet::of(Color::White)),
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(4),
    toughness: Some(4),
    keywords: Keywords::of(&[Keyword::Flying, Keyword::Vigilance]),
    ..token!(Angel Warrior)
};

/// "Create a 4/4 white Angel Warrior creature token with flying and vigilance. If this spell was foretold, create X of those tokens
/// instead." X is the one chosen for the foretell cost as the spell was cast (CR 107.3a, 601.2b).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let count = if foretell::was_foretold(g, item.object) { item.x } else { 1 };
    tokens::create(g, item.controller, &ANGEL_WARRIOR, count)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], effect),
    abilities: &[foretell::ABILITY],
    foretell: Some(mana("{X}{X}{W}")),
    ..oracle::STARNHEIM_UNLEASHED
};

pub static EXTRA: &[&CardDef] = &[&ANGEL_WARRIOR];

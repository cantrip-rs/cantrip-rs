use cantrip_api::*;
use cantrip_mechanics::{foretell, tokens};
use cantrip_oracle as oracle;

/// "Create a 4/4 white Angel Warrior creature token with flying and vigilance. If this spell was foretold, create X of those tokens
/// instead." X is the one chosen for the foretell cost as the spell was cast (CR 107.3a, 601.2b).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let count = if foretell::was_foretold(g, item.object) { item.x } else { 1 };
    tokens::create(g, item.controller, &tokens::ANGEL_WARRIOR, count)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], effect),
    abilities: &[foretell::ABILITY],
    foretell: Some(mana("{X}{X}{W}")),
    ..oracle::STARNHEIM_UNLEASHED
};

pub static EXTRA: &[&CardDef] = &[&tokens::ANGEL_WARRIOR];

use cantrip_api::*;
use cantrip_mechanics::{flashback, tokens};
use cantrip_oracle as oracle;

/// "Create thirteen tapped 2/2 black Zombie creature tokens" (CR 111.1): all thirteen at once, tapped.
fn create_thirteen_tapped_zombies(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create_tapped(g, item.controller, &tokens::ZOMBIE, 13)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], create_thirteen_tapped_zombies),
    ways: &[flashback::way(cost("{7}{B}{B}{B}"), "Flashback {7}{B}{B}{B}")],
    ..oracle::ARMY_OF_THE_DAMNED
};

pub static EXTRA: &[&CardDef] = &[&tokens::ZOMBIE];

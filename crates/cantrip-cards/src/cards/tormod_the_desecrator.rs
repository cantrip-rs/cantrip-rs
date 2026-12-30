use cantrip_api::*;
use cantrip_mechanics::{tokens, triggers};
use cantrip_oracle as oracle;

/// "Create a tapped 2/2 black Zombie creature token" (CR 701.7a, 111.2).
fn create_a_tapped_zombie(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create_tapped(g, item.controller, &tokens::ZOMBIE, 1)?;
    Ok(())
}

/// Partner is a deck construction ability (CR 702.124) and does nothing in the game.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::CARDS_LEAVE_YOUR_GRAVEYARD,
        create_a_tapped_zombie,
        "Whenever one or more cards leave your graveyard, create a tapped 2/2 black Zombie creature token.",
    )
    .once_per_batch()],
    ..oracle::TORMOD_THE_DESECRATOR
};

pub static EXTRA: &[&CardDef] = &[&tokens::ZOMBIE];

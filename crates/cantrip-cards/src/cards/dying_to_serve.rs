use cantrip_api::*;
use cantrip_mechanics::{tokens, triggers};
use cantrip_oracle as oracle;

/// "Whenever you discard one or more cards, create a tapped 2/2 black Zombie creature token." (CR 603.2c): one token for the
/// whole batch of discards, created tapped (CR 111.1). Magmakin Artillerist and Cryptcaller Chariot take the same batch.
fn create_a_tapped_zombie(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create_tapped(g, item.controller, &tokens::ZOMBIE, 1)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOU_DISCARD,
        create_a_tapped_zombie,
        "Whenever you discard one or more cards, create a tapped 2/2 black Zombie creature token. This ability triggers only once each turn.",
    )
    .once_per_batch()
    .triggers_each_turn(1)],
    ..oracle::DYING_TO_SERVE
};

pub static EXTRA: &[&CardDef] = &[&tokens::ZOMBIE];

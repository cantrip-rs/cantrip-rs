use cantrip_api::*;
use cantrip_mechanics::tokens;
use cantrip_oracle as oracle;

/// "Create X tapped 2/2 black Zombie creature tokens" (CR 111.1, 111.4): X is the value announced for this spell (CR 107.3).
fn create_x_tapped_zombies(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create_tapped(g, item.controller, &tokens::ZOMBIE, item.x)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], create_x_tapped_zombies),
    ..oracle::EMPTY_THE_PITS
};

pub static EXTRA: &[&CardDef] = &[&tokens::ZOMBIE];

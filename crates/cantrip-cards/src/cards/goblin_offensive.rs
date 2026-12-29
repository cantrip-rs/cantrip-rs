use cantrip_api::*;
use cantrip_mechanics::tokens;
use cantrip_oracle as oracle;

/// "Create X 1/1 red Goblin creature tokens." (CR 107.3a, 111.1): X as announced, all made at once.
fn create_x_goblins(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &tokens::GOBLIN, item.x)?;
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], create_x_goblins), ..oracle::GOBLIN_OFFENSIVE };

pub static EXTRA: &[&CardDef] = &[&tokens::GOBLIN];

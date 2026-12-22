use cantrip_api::*;
use cantrip_mechanics::tokens;
use cantrip_oracle as oracle;

/// "Create X 1/1 white Warrior creature tokens." X is the number chosen, not the mana actually spent (CR 107.3a), and the
/// tokens are created together, as one event (CR 111.1).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &tokens::WARRIOR_WHITE, item.x as u32)?;
    Ok(())
}

pub static EXTRA: &[&CardDef] = &[&tokens::WARRIOR_WHITE];

pub static CARD: CardDef = CardDef { spell: spell(&[], effect), ..oracle::SECURE_THE_WASTES };

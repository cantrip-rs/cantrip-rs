use cantrip_api::*;
use cantrip_oracle as oracle;

/// "Add {R}{R}{R}{R}{R}." A spell, never a mana ability (CR 605.5b): the mana is added as the spell resolves
/// from the stack, to its controller's pool, and empties from it at the end of the step (CR 106.4).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.add_mana(item.controller, Mana::R, 5);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], effect), ..oracle::SEETHING_SONG };

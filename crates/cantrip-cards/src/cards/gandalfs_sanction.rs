use cantrip_api::*;
use cantrip_mechanics::{effects, excess, targets};
use cantrip_oracle as oracle;

/// "Gandalf's Sanction deals X damage to target creature, where X is the number of instant and sorcery cards in your graveyard.
/// Excess damage is dealt to that creature's controller instead." (CR 608.2h, 120.4a): counted as it resolves, the spell itself
/// still on the stack.
fn damage_with_excess(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    let x = effects::instant_and_sorcery_cards_in_graveyard(g, item.controller) as u32;
    excess::damage_with_excess_to_its_controller(g, item.object, creature, x);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::CREATURE], damage_with_excess), ..oracle::GANDALFS_SANCTION };

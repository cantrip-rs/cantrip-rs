use cantrip_api::*;
use cantrip_mechanics::{destroy_target, targets};
use cantrip_oracle as oracle;

/// "Destroy target creature. Return up to one target creature card from your graveyard to your hand." (CR 608.2b): each target is
/// judged on its own; the card return happens only if its target is still in your graveyard as the spell resolves.
fn destroy_and_return_a_creature_card(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    destroy_target(g, item, 0);
    g.end_sentence();
    if let Some(card) = targets::object(g, item, 1) {
        g.return_to_hand(&[card]);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE, targets::CREATURE_CARD_IN_YOUR_GRAVEYARD.optional()], destroy_and_return_a_creature_card),
    ..oracle::LETHAL_PROTECTION
};

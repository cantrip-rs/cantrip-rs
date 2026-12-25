use cantrip_api::*;
use cantrip_mechanics::{cards_in_hand, damage_each_target, effects, targets};
use cantrip_oracle as oracle;

/// "Twinstrike deals 2 damage to each of two target creatures. Hellbent — Destroy those creatures instead if you have no cards in
/// hand" (CR 402.1, 608.2c): the hand is read as the spell resolves. Both creatures are dealt the damage, or destroyed, together; one
/// that has become an illegal target is left out of either (CR 608.2b).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if cards_in_hand(g, item.controller) == 0 {
        return effects::destroy_each_target(g, item);
    }
    damage_each_target(g, item, 2);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::CREATURE.between(2, 2)], effect), ..oracle::TWINSTRIKE };

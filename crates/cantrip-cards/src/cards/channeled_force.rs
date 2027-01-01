use cantrip_api::*;
use cantrip_mechanics::{damage_target, targets};
use cantrip_oracle as oracle;

/// "Target player draws X cards. Channeled Force deals X damage to up to one target creature or planeswalker." (CR 608.2b-c): each
/// part happens to its own target if that one is still legal, the draw first. X is the number of cards discarded as the cost.
fn draw_and_damage(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(player) = targets::player(g, item, 0) {
        g.draw(player, item.x);
    }
    g.end_sentence();
    if item.target_count > 1 {
        damage_target(g, item, 1, item.x);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::PLAYER, targets::CREATURE_OR_PLANESWALKER.between(0, 1)], draw_and_damage),
    // "As an additional cost to cast this spell, discard X cards." (CR 601.2b, 118.8, 107.3a): X is announced even when cast
    // without paying its mana cost, since {X} is in no mana cost (the card's ruling).
    additional_cost: Some(discard_x_cards()),
    ..oracle::CHANNELED_FORCE
};

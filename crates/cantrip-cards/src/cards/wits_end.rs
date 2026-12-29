use cantrip_api::*;
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

/// "Target player discards their hand." (CR 701.9a, 608.2b): the player the spell targets, if still a legal target as it
/// resolves, has every card of their hand discarded together. Nobody chooses, and nothing happens to any other hand.
fn target_player_discards_their_hand(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(player) = targets::player(g, item, 0) {
        g.discard_hand(player);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::PLAYER], target_player_discards_their_hand),
    ..oracle::WITS_END
};

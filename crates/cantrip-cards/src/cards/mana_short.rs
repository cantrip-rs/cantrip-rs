use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Tap all lands target player controls and that player loses all unspent mana." (CR 608.2, 701.26a).
fn tap_all_lands_target_player(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::tap_all_lands_first_target_player_controls(g, item)?;
    g.end_sentence();
    if let Some(player) = targets::player(g, item, 0) {
        g.empty_mana_pool(player);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::PLAYER], tap_all_lands_target_player),
    ..oracle::MANA_SHORT
};

use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Target player mills X cards and you gain X life." (CR 701.17a, 119.3, 107.3a): nothing happens if the target is no longer
/// a legal player (CR 608.2b); otherwise the player mills X and you gain X life.
fn target_player_mills_x_and_you_gain_x_life(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = targets::player(g, item, 0) else { return Ok(()) };
    g.mill(player, item.x);
    effects::gain_life(g, item, item.x as i32)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::PLAYER], target_player_mills_x_and_you_gain_x_life),
    ..oracle::PSYCHIC_DRAIN
};

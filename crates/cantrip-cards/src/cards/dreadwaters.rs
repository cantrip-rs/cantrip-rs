use cantrip_api::*;
use cantrip_mechanics::{lands_you_control, targets};
use cantrip_oracle as oracle;

/// "Target player mills X cards, where X is the number of lands you control." (CR 701.17a, 107.3a): the target is read first
/// (CR 608.2b), and the lands are counted as the spell resolves.
fn target_player_mills_as_many_as_lands_you_control(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(player) = targets::player(g, item, 0) {
        let x = lands_you_control(g, item.controller) as u32;
        g.mill(player, x);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::PLAYER], target_player_mills_as_many_as_lands_you_control),
    ..oracle::DREADWATERS
};

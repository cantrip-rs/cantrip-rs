use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Target creature gets -3/-3 until end of turn. Target player mills three cards." (CR 701.17a): each target is read on its own
/// (CR 608.2b), so the creature and the player are affected independently.
fn target_creature_gets_minus_three_and_target_player_mills_three(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::target_creature_gets::<-3, -3>(g, item)?;
    if let Some(player) = targets::player(g, item, 1) {
        g.mill(player, 3);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE, targets::PLAYER], target_creature_gets_minus_three_and_target_player_mills_three),
    ..oracle::DEAL_GONE_BAD
};

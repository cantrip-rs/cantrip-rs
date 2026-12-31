use cantrip_api::*;
use cantrip_mechanics::{first_target_player_sacrifices_a_creature, targets};
use cantrip_oracle as oracle;

/// "Target player sacrifices a creature of their choice and loses 1 life." (CR 701.21a, 119.3, 608.2b): the life is lost by a
/// player still a legal target even with no creature to sacrifice (the ruling).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = targets::player(g, item, 0) else { return Ok(()) };
    first_target_player_sacrifices_a_creature(g, item)?;
    g.lose_life(player, 1);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::PLAYER], effect), ..oracle::GETHS_VERDICT };

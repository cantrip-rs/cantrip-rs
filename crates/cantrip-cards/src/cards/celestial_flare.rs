use cantrip_api::*;
use cantrip_mechanics::{sacrifice_one_of, targets};
use cantrip_oracle as oracle;

/// "Target player sacrifices an attacking or blocking creature of their choice." (CR 701.21a, 506.4): the choice is theirs,
/// among their creatures that are attacking or blocking as this resolves.
fn flare(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = targets::player(g, item, 0) else { return Ok(()) };
    let fighting: Vec<ObjectId> = g.permanents_of(player).into_iter().filter(|&id| g.is_attacking(id) || g.is_blocking(id)).collect();
    sacrifice_one_of(g, player, item.object, 1, fighting)?;
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::PLAYER], flare), ..oracle::CELESTIAL_FLARE };

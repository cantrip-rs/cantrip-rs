use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Target player gains 2 life for each creature on the battlefield." (CR 119.3, 608.2h): everyone's creatures, counted as
/// this resolves (the ruling). Nothing happens if the player is no longer a legal target (CR 608.2b).
fn congregate(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = targets::player(g, item, 0) else { return Ok(()) };
    let creatures = effects::creatures_on_the_battlefield(g).len();
    g.gain_life(player, 2 * creatures as i32);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::PLAYER], congregate), ..oracle::CONGREGATE };

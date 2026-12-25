use cantrip_api::*;
use cantrip_mechanics::{choose, targets};
use cantrip_oracle as oracle;

/// "Separate all creatures target player controls into two piles. Destroy all creatures in the pile of that player's choice. They
/// can't be regenerated." (CR 700.3, 608.2c-d, 701.19c): you separate them, that player chooses, and the pile is destroyed at once.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = targets::player(g, item, 0) else { return Ok(()) };
    let (chosen, _) = choose::you_separate_the_creatures_of(g, item, player)?;
    g.destroy_all_no_regen(&chosen);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::PLAYER], effect), ..oracle::DO_OR_DIE };

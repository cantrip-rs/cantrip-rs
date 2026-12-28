use cantrip_api::*;
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

/// "Target player draws X cards and loses X life." (CR 107.3a, 121.1, 119.3, 608.2b): the life is lost in the full X, even
/// when the library ran out (CR 121.4).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = targets::player(g, item, 0) else { return Ok(()) };
    g.draw(player, item.x);
    g.lose_life(player, item.x as i32);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::PLAYER], effect), ..oracle::DAMNABLE_PACT };

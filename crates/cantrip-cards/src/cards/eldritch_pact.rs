use cantrip_api::*;
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

/// "Target player draws X cards and loses X life, where X is the number of cards in their graveyard." (CR 121.1, 119.3, 608.2b): X is
/// counted as the spell resolves, and nothing happens if the target player is no longer legal.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = targets::player(g, item, 0) else { return Ok(()) };
    let x = g.state().graveyard_cards(player).count() as u32;
    g.draw(player, x);
    g.lose_life(player, x as i32);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::PLAYER], effect), ..oracle::ELDRITCH_PACT };

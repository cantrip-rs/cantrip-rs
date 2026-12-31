use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_mechanics::creature_cards_in_graveyard;
use cantrip_oracle as oracle;

/// "When this creature dies, you draw X cards and you lose X life, where X is the number of creature cards in target player's
/// graveyard." (CR 603.3d, 608.2b): the target is chosen as the trigger goes on the stack; X is counted as it resolves, so a
/// target graveyard that changed meanwhile is counted as it then stands, and this creature counts itself when it is in it.
fn draw_and_lose_per_creature_in_target_graveyard(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = targets::player(g, item, 0) else { return Ok(()) };
    let x = creature_cards_in_graveyard(g, player) as u32;
    effects::draw(g, item, x)?;
    g.lose_life(item.controller, x as i32);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_DIES,
        draw_and_lose_per_creature_in_target_graveyard,
        "When this creature dies, you draw X cards and you lose X life, where X is the number of creature cards in target player's graveyard.",
    )
    .targets(&[targets::PLAYER])],
    ..oracle::CORPSE_AUGUR
};

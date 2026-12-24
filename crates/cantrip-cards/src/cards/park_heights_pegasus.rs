use cantrip_api::*;
use cantrip_mechanics::{effects, history, triggers};
use cantrip_oracle as oracle;

/// "Draw a card if you had two or more creatures enter the battlefield under your control this turn" (CR 121.1, 608.2c): the "if" is
/// part of the instruction, not an intervening "if" (it doesn't follow the trigger event, CR 603.4), so the ability always triggers
/// and the creatures are counted only as it resolves. One that has left the battlefield since still entered.
fn draw_if_two_or_more_creatures_entered(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if history::creatures_entered_under_control_this_turn(g.history(), item.controller) >= 2 {
        effects::draw(g, item, 1)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER,
        draw_if_two_or_more_creatures_entered,
        "Whenever this creature deals combat damage to a player, draw a card if you had two or more creatures enter the battlefield under your control this turn.",
    )],
    ..oracle::PARK_HEIGHTS_PEGASUS
};

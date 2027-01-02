use cantrip_api::*;
use cantrip_mechanics::{effects, history, triggers};
use cantrip_oracle as oracle;

const DRAW: Question = Question::new("Draw", "draw a card?", "A player other than Ludevic's controller lost life this turn", "Draw", "Don't draw");

/// "That player may draw a card if a player other than you lost life this turn." (CR 608.2h, 119.3): no intervening "if", so it triggers
/// in each player's end step and asks as it resolves. The player drawing may be the one who lost life, and one who has left the game
/// since counts (the rulings).
fn that_player_may_draw(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = item.subject.player() else { return Ok(()) };
    if history::an_opponent_lost_life_this_turn(g, item.controller) {
        effects::may_draw(g, player, item.object, 1, &DRAW)?;
    }
    Ok(())
}

/// Partner is a deck-building rule (CR 702.124a) with nothing to do in the game.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::EACH_PLAYERS_END_STEP,
        that_player_may_draw,
        "At the beginning of each player's end step, that player may draw a card if a player other than you lost life this turn.",
    )],
    ..oracle::LUDEVIC_NECRO_ALCHEMIST
};

use cantrip_api::*;
use cantrip_mechanics::{damage_target, history, targets};
use cantrip_oracle as oracle;

/// "Target player draws two cards, then Cerebral Vortex deals damage to that player equal to the number of cards they've drawn
/// this turn." (CR 121.1, 120.3, 608.2c): every card that player actually drew this turn, these two included, counted after
/// the draws; a draw that was replaced or found no card is none.
fn draw_two_then_damage_by_cards_drawn(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = targets::player(g, item, 0) else { return Ok(()) };
    g.draw(player, 2);
    g.end_sentence();
    let drawn = history::drawn_this_turn(g, player) as u32;
    damage_target(g, item, 0, drawn);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::PLAYER], draw_two_then_damage_by_cards_drawn), ..oracle::CEREBRAL_VORTEX };

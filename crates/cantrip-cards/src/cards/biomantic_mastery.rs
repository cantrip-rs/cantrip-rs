use cantrip_api::*;
use cantrip_mechanics::{creatures_you_control, effects, targets};
use cantrip_oracle as oracle;

/// "Draw a card for each creature target player controls, then draw a card for each creature another target player
/// controls" (CR 121.2, 115.3): each count is the creatures that player controls as its instruction is done. A target that
/// has become illegal draws nothing for its half (CR 608.2b). The two targets are different players (CR 115.3).
fn draw_for_each_creature_of_each_target_player(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(first) = targets::player(g, item, 0) {
        let n = creatures_you_control(g, first) as u32;
        effects::draw(g, item, n)?;
    }
    g.end_sentence();
    if let Some(second) = targets::player(g, item, 1) {
        let n = creatures_you_control(g, second) as u32;
        effects::draw(g, item, n)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::PLAYER, targets::PLAYER_OTHER_THAN_THOSE_CHOSEN], draw_for_each_creature_of_each_target_player),
    ..oracle::BIOMANTIC_MASTERY
};

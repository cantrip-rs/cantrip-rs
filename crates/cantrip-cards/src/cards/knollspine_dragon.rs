use cantrip_api::*;
use cantrip_mechanics::{effects, history, targets, triggers};
use cantrip_oracle as oracle;

const ASK: Question = Question::new("Discard", "discard your hand?", "If you do, draw cards equal to the damage dealt to target opponent this turn", "Discard, then draw", "Keep your hand");

/// "When this creature enters, you may discard your hand and draw cards equal to the damage dealt to target opponent this turn"
/// (CR 603.3d, 608.2c-d, 121.1): the damage is every amount dealt to that player this turn, combat or not, and a prevented or
/// zero-amount instance is not dealt. The discard does not change it; no target means nothing to do.
fn may_discard_hand_then_draw_damage_dealt_to_opponent(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(opponent) = targets::player(&*g, item, 0) else { return Ok(()) };
    if effects::may_discard_hand(g, item, &ASK)?.is_some() {
        let dealt = history::damage_dealt_to_player_this_turn(g.history(), opponent);
        g.draw(item.controller, dealt);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        may_discard_hand_then_draw_damage_dealt_to_opponent,
        "When this creature enters, you may discard your hand and draw cards equal to the damage dealt to target opponent this turn.",
    )
    .targets(&[targets::OPPONENT])],
    ..oracle::KNOLLSPINE_DRAGON
};

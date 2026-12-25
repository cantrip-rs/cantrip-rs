use cantrip_api::*;
use cantrip_mechanics::{effects, history, triggers};
use cantrip_oracle as oracle;

const ASK: Question = Question::new("Discard", "discard your hand?", "If you do, draw a card for each card you've discarded this turn", "Discard, then draw", "Keep your hand");

/// "Whenever Astonishing Spider-Man attacks, you may discard your hand. If you do, draw a card for each card you've discarded
/// this turn" (CR 603.2, 608.2c-d, 121.1): the count is the cards this player has discarded this turn as the draw happens, so
/// an empty hand that is discarded still counts the discards made earlier in the turn.
fn may_discard_hand_to_draw_for_discards(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let player = item.controller;
    if effects::may_discard_hand(g, item, &ASK)?.is_some() {
        let discarded = history::cards_discarded_this_turn(&*g, player);
        g.draw(player, discarded);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ATTACKS,
        may_discard_hand_to_draw_for_discards,
        "Whenever Astonishing Spider-Man attacks, you may discard your hand. If you do, draw a card for each card you've discarded this turn.",
    )],
    ..oracle::ASTONISHING_SPIDER_MAN
};

use cantrip_api::*;
use cantrip_mechanics::{combat, effects, triggers};
use cantrip_oracle as oracle;

// "Choose a Background" (CR 702.124k) does nothing in play: the deck rules read it from the Oracle text, as for Gut, True Soul Zealot.

const ASK: Question = Question::new("Discard", "discard your hand?", "If you do, draw a card for each player being attacked", "Discard, then draw", "Keep your hand");

/// "You may discard your hand. If you do, draw a card for each player being attacked": an empty hand may be discarded too (a ruling
/// of 2022-06-10), and the players are counted as the ability resolves (CR 608.2h).
fn discard_hand_to_draw_for_each_player_attacked(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if effects::may_discard_hand(g, item, &ASK)?.is_some() {
        let count = combat::players_being_attacked(g);
        g.draw(item.controller, count);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ATTACKS,
        discard_hand_to_draw_for_each_player_attacked,
        "Whenever Amber Gristle O'Maul attacks, you may discard your hand. If you do, draw a card for each player being attacked.",
    )],
    ..oracle::AMBER_GRISTLE_OMAUL
};

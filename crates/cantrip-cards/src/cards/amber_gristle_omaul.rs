use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

// "Choose a Background" (CR 702.124k) does nothing in play: the deck rules read it from the Oracle text, as for Gut, True Soul Zealot.

const ASK: Question = Question::new("Discard", "discard your hand?", "If you do, draw a card for each player being attacked", "Discard, then draw", "Keep your hand");

/// "Each player being attacked" (CR 508.1b): the players that at least one creature still attacking is attacking, each once. A creature
/// removed from combat no longer attacks anyone (CR 506.4), and one attacking a planeswalker or a battle is not attacking a player.
fn players_being_attacked(q: &dyn Query) -> u32 {
    let mut attacked: Vec<PlayerId> = Vec::new();
    for attacker in q.state().attackers.iter() {
        if let Target::Player(player) = attacker.target
            && !attacked.contains(&player)
        {
            attacked.push(player);
        }
    }
    attacked.len() as u32
}

/// "You may discard your hand. If you do, draw a card for each player being attacked": an empty hand may be discarded too (a ruling
/// of 2022-06-10), and the players are counted as the ability resolves (CR 608.2h).
fn discard_hand_to_draw_for_each_player_attacked(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if effects::may_discard_hand(g, item, &ASK)?.is_some() {
        let count = players_being_attacked(g);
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

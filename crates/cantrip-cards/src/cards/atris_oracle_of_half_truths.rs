use cantrip_api::*;
use cantrip_mechanics::{choose, targets, triggers};
use cantrip_oracle as oracle;

/// "When Atris enters, target opponent looks at the top three cards of your library and separates them into a face-down pile and
/// a face-up pile. Put one pile into your hand and the other into your graveyard" (CR 700.3, 608.2c-d, 115.1): the targeted
/// opponent separates (CR 700.3a) and you, the controller of Atris, choose the pile that goes into your hand (CR 608.2d). The
/// face-up cards are revealed to every player, and a face-up pile that goes to hand is revealed as it moves (CR 701.20a); the
/// face-down pile never is. An opponent who has left the game, or an empty library, makes this do nothing (CR 608.2b).
fn target_opponent_separates_top_three_you_keep_a_pile(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let Some(opponent) = targets::player(g, item, 0) else { return Ok(()) };
    let top = cantrip_mechanics::top_of_library(g, you, 3);
    if top.is_empty() {
        return Ok(());
    }
    let (face_down, face_up) = choose::separate_face_down_and_face_up(g, opponent, item.object, top)?;
    let (keep, rest) = choose::face_down_or_face_up_pile(g, you, item.object, face_down, face_up.clone())?;
    if keep == face_up {
        g.return_to_hand_revealed(&keep);
    } else {
        g.return_to_hand(&keep);
    }
    g.put_into_graveyard(&rest);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        target_opponent_separates_top_three_you_keep_a_pile,
        "When Atris enters, target opponent looks at the top three cards of your library and separates them into a face-down pile and a face-up pile. Put one pile into your hand and the other into your graveyard.",
    )
    .targets(&[targets::OPPONENT])],
    ..oracle::ATRIS_ORACLE_OF_HALF_TRUTHS
};

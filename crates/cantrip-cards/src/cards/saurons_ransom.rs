use cantrip_api::*;
use cantrip_mechanics::{choose, the_ring};
use cantrip_oracle as oracle;

/// "Choose an opponent. They look at the top four cards of your library and separate them into a face-down pile and a face-up
/// pile. Put one pile into your hand and the other into your graveyard." The opponent is chosen without being targeted (CR 115.10a)
/// and separates (CR 700.3a); you see the face-up cards and only the number of the face-down ones as you choose the pile to keep (CR
/// 608.2d). A face-up pile that goes to hand is revealed as it moves (CR 701.20a), a face-down one never is.
fn an_opponent_separates_the_top_four_you_keep_a_pile(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let opponents: Vec<PlayerId> = g.state().opponents(you).collect();
    let verb = "looks at the top four cards of your library and separates them into a face-down pile and a face-up pile";
    let Some(opponent) = choose::player(g, you, item.object, opponents, verb, 0)? else { return Ok(()) };
    let top = cantrip_mechanics::top_of_library(g, you, 4);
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

/// The piles, then "The Ring tempts you" (CR 701.54a), which it does whatever the piles held, with an empty library too.
fn separate_then_the_ring_tempts_you(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    an_opponent_separates_the_top_four_you_keep_a_pile(g, item)?;
    the_ring::the_ring_tempts_you(g, item)
}

pub static CARD: CardDef = CardDef { spell: spell(&[], separate_then_the_ring_tempts_you), ..oracle::SAURONS_RANSOM };

use cantrip_api::*;
use cantrip_mechanics::{choose, top_of_library};
use cantrip_oracle as oracle;

/// "Exile the top three cards of your library in a face-down pile, then exile the top three cards of your library in another
/// face-down pile. Look at the cards in each pile, then turn a pile of your choice face up. An opponent chooses one of those piles. Put
/// that pile into your hand and the other into your graveyard. You lose 3 life." (CR 406.3, 700.3, 608.2c-d): the library makes the
/// piles, so with fewer than six cards the second is smaller or empty (the ruling). Only you look at them; the pile you choose is
/// turned up for every player, and the opponent, chosen without being targeted, sees of the other only how many cards it holds. The
/// life is lost whatever the piles held.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let top = top_of_library(g, you, 3);
    let first = g.exile_face_down(&top, None);
    let top = top_of_library(g, you, 3);
    let second = g.exile_face_down(&top, None);
    let looked: Vec<ObjectId> = first.iter().chain(&second).copied().collect();
    if !looked.is_empty() {
        g.look_at(you, &looked);
        let (face_up, face_down) = choose::pile(g, you, item.object, first, second)?;
        g.turn_exiled_face_up(&face_up);
        let verb = "chooses which of the two piles you put into your hand; the other goes into your graveyard";
        if let Some(opponent) = choose::an_opponent(g, you, item.object, verb, 0)? {
            let (hand, graveyard) = choose::face_down_or_face_up_pile(g, opponent, item.object, face_down, face_up)?;
            g.return_to_hand(&hand);
            g.put_into_graveyard(&graveyard);
        }
    }
    g.lose_life(you, 3);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], effect), ..oracle::HOSTILE_NEGOTIATIONS };

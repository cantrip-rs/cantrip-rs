use cantrip_api::*;
use cantrip_mechanics::{top_of_library, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "When this creature enters, reveal the top two cards of your library. Put one of them into your hand and the other into your
/// graveyard. If you put an artifact card into your hand this way, you gain 3 life." (CR 701.20a, 400.3, 608.2c): the two cards are
/// revealed to every player; the controller chooses exactly one for the hand (CR 608.2d) and the other goes to the graveyard. A
/// library of one card gives that card to the hand (CR 609.3); an empty one does nothing. The life is gained only if the card that
/// went to the hand is an artifact card (CR 608.2c).
fn reveal_two_one_to_hand_other_to_graveyard(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let revealed = top_of_library(g, you, 2);
    if revealed.is_empty() {
        return Ok(());
    }
    g.reveal(you, &revealed);
    let (to_hand, to_graveyard) = if revealed.len() == 1 {
        (revealed.clone(), Vec::new())
    } else {
        // Destination 0 is the hand, destination 1 the graveyard: exactly one card each.
        let ask = RequestKind::DistributeCards {
            source: item.object,
            cards: revealed.clone(),
            destinations: vec![
                Destination { kind: DestinationKind::Hand, min: 1, max: 1, eligible: revealed.clone() },
                Destination { kind: DestinationKind::Graveyard, min: 1, max: 1, eligible: revealed.clone() },
            ],
            may_shuffle: false,
        };
        let mut hand = Vec::new();
        let mut graveyard = Vec::new();
        if let Answer::Placements { placements, .. } = g.ask(you, ask)? {
            hand = placements.first().cloned().unwrap_or_default();
            graveyard = placements.get(1).cloned().unwrap_or_default();
        }
        (hand, graveyard)
    };
    // One instruction moves both cards (CR 608.2c), and "an artifact card" is read before the move (CR 400.7).
    let artifact_to_hand = to_hand.iter().any(|&c| g.chars(c).is(CardType::Artifact));
    let mut moves: Vec<(ObjectId, Zone)> = to_hand.iter().map(|&c| (c, Zone::hand(you))).collect();
    moves.extend(to_graveyard.iter().map(|&c| (c, Zone::graveyard(you))));
    g.move_together_revealed(&moves, MoveReason::Other);
    if artifact_to_hand {
        g.gain_life(you, 3);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        reveal_two_one_to_hand_other_to_graveyard,
        "When this creature enters, reveal the top two cards of your library. Put one of them into your hand and the other into your graveyard. If you put an artifact card into your hand this way, you gain 3 life.",
    )],
    ..oracle::CHROME_COURIER
};

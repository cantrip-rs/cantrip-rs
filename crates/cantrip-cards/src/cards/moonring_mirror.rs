use cantrip_api::*;
use cantrip_mechanics::{effects, hand, library, triggers};
use cantrip_oracle as oracle;

const EXILE_HAND: Question = Question::new(
    "ExileHandFaceDown",
    "exile all cards from your hand face down and put the other cards you own exiled with this into your hand?",
    "Chosen as the ability resolves",
    "Exile your hand",
    "Don't",
);

/// "You may exile all cards from your hand face down. If you do, put all other cards you own exiled with this artifact into your hand"
/// (CR 607.2a, 608.2c): the cards that either ability exiled before, never those just exiled from the hand (the ruling). Choosing to
/// exile an empty hand counts as doing so (CR 118.12).
fn may_swap_hands(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if effects::ask_may(g, item.controller, item.object, Purpose::Ask(&EXILE_HAND))? {
        let others: Vec<ObjectId> = g.exiled_with(g.linked(item)).into_iter().filter(|&card| g.obj(card).owner == item.controller).collect();
        hand::exile_hand_face_down(g, item, item.controller);
        g.end_sentence();
        g.return_to_hand(&others);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::YOU_DRAW_A_CARD,
            library::exile_top_card_face_down_unseen,
            "Whenever you draw a card, exile the top card of your library face down.",
        ),
        triggered(
            triggers::YOUR_UPKEEP,
            may_swap_hands,
            "At the beginning of your upkeep, you may exile all cards from your hand face down. If you do, put all other cards you own exiled with this artifact into your hand.",
        ),
    ],
    ..oracle::MOONRING_MIRROR
};

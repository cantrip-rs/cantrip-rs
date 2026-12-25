use cantrip_api::*;
use cantrip_mechanics::replacements::{instead_of_drawing, you_would_draw_a_card};
use cantrip_mechanics::{face_down_pile, triggers};
use cantrip_oracle as oracle;

static ASK: Question = Question::new(
    "Parallel Thoughts",
    "put the top card of the pile exiled with {source} into your hand instead of drawing a card?",
    "If you don't, the draw goes on as it was.",
    "Take from the pile",
    "Draw",
);

/// "You may instead put the top card of the pile you exiled into your hand" (CR 607.2a, 614.6). The pile came out of the library
/// of the player who exiled it, so its cards are theirs: a player who has since gained control of this enchantment exiled no pile.
/// With no card to take, the draw is still replaced, by nothing (the ruling).
fn take_the_top_of_your_pile(g: &mut dyn Game, asker: &Asker, _: &[Replaced]) -> Vec<Together> {
    let mut tops = face_down_pile::tops(g, asker);
    tops.retain(|&card| g.obj(card).owner == asker.controller);
    g.return_to_hand(&tops);
    Vec::new()
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        face_down_pile::search_for_cards_and_exile_them_in_a_face_down_pile::<7>,
        "When this enchantment enters, search your library for seven cards, exile them in a face-down pile, and shuffle that pile. Then shuffle your library.",
    )],
    replacements: &[replacement(
        ReplacementKind::Draw,
        you_would_draw_a_card,
        instead_of_drawing,
        "If you would draw a card, you may instead put the top card of the pile you exiled into your hand.",
    )
    .then(take_the_top_of_your_pile)
    .optional(&ASK)],
    ..oracle::PARALLEL_THOUGHTS
};

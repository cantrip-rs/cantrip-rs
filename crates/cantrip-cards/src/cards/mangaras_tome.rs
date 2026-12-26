use cantrip_api::*;
use cantrip_mechanics::{face_down_pile, replacements, triggers};
use cantrip_oracle as oracle;

/// "Instead put the top card of the exiled pile into its owner's hand" (CR 607.2a). With no card left the draw is still replaced,
/// by nothing (the ruling).
fn top_of_the_pile(g: &mut dyn Game, asker: &Asker, _: ObjectId, _: &[Replaced]) -> Vec<Together> {
    let tops = face_down_pile::tops(g, asker);
    g.return_to_hand(&tops);
    Vec::new()
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ENTERS,
            face_down_pile::search_for_cards_and_exile_them_in_a_face_down_pile::<5>,
            "When this artifact enters, search your library for five cards, exile them in a face-down pile, and shuffle that pile. Then shuffle your library.",
        ),
        ability(
            cost("{2}"),
            replacements::make_replacement_this_turn,
            "{2}: The next time you would draw a card this turn, instead put the top card of the exiled pile into its owner's hand.",
        ),
    ],
    granted_replacements: &[replacements::next_draw_this_turn_instead("instead put the top card of the exiled pile into its owner's hand")
    .then(top_of_the_pile)
    .text("The next time you would draw a card this turn, instead put the top card of the exiled pile into its owner's hand.")],
    ..oracle::MANGARAS_TOME
};

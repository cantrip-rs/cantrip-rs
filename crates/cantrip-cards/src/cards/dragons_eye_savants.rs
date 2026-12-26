use cantrip_api::*;
use cantrip_mechanics::{hand, morph, reveal_cost, targets, triggers};
use cantrip_oracle as oracle;

/// "A blue card" (CR 105.2), the color word read through the card's own text (CR 612).
fn blue(q: &dyn Query, asker: &Asker, id: ObjectId) -> bool {
    q.chars(id).colors.has(q.words(asker.source).color(Color::Blue))
}

pub static CARD: CardDef = CardDef {
    ways: &[morph::way(reveal_cost::reveal_a_card(blue, "blue card"), "Morph\u{2014}Reveal a blue card in your hand.")],
    abilities: &[triggered(triggers::THIS_TURNED_FACE_UP, hand::look_at_target_players_hand, "When this creature is turned face up, look at target opponent's hand.")
        .targets(&[targets::OPPONENT])],
    ..oracle::DRAGONS_EYE_SAVANTS
};

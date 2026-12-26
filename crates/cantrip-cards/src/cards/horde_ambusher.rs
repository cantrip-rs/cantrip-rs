use cantrip_api::*;
use cantrip_mechanics::{effects, morph, reveal_cost, targets, triggers};
use cantrip_oracle as oracle;

/// "A red card" (CR 105.2), the color word read through the card's own text (CR 612).
fn red(q: &dyn Query, asker: &Asker, id: ObjectId) -> bool {
    q.chars(id).colors.has(q.words(asker.source).color(Color::Red))
}

pub static CARD: CardDef = CardDef {
    ways: &[morph::way(reveal_cost::reveal_a_card(red, "red card"), "Morph\u{2014}Reveal a red card in your hand.")],
    abilities: &[
        triggered(triggers::THIS_BLOCKS, effects::source_deals_one_to_controller, "Whenever this creature blocks, it deals 1 damage to you."),
        triggered(triggers::THIS_TURNED_FACE_UP, effects::first_target_cant_block_this_turn, "When this creature is turned face up, target creature can't block this turn.")
            .targets(&[targets::CREATURE]),
    ],
    ..oracle::HORDE_AMBUSHER
};

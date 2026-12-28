use cantrip_api::*;
use cantrip_mechanics::{effects, freerunning, targets};
use cantrip_oracle as oracle;

/// "Return a blue creature you control to its owner's hand." (CR 118.3): the cost's filter is a blue creature.
fn blue_creature(q: &dyn Query, asker: &Asker, id: ObjectId) -> bool {
    q.chars(id).is(CardType::Creature) && q.chars(id).colors.has(q.words(asker.source).color(Color::Blue))
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], effects::return_first_target_to_hand_then_draw_a_card),
    ways: &[freerunning::way_with_cost(Cost::return_to_hand(1, blue_creature), "Freerunning\u{2014}Return a blue creature you control to its owner's hand")],
    ..oracle::ESCAPE_DETECTION
};

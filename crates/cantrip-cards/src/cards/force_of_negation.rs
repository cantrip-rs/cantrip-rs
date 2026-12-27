use cantrip_api::*;
use cantrip_mechanics::{effects, not_your_turn, targets};
use cantrip_oracle as oracle;

fn blue_card(q: &dyn Query, asker: &Asker, id: ObjectId) -> bool {
    q.chars(id).colors.has(q.words(asker.source).color(Color::Blue))
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::NONCREATURE_SPELL], effects::counter_first_target_into_exile),
    ways: &[way(exile_from_hand(1, blue_card), ZoneKind::Hand, "Exile a blue card from your hand")
        .condition(not_your_turn)],
    ..oracle::FORCE_OF_NEGATION
};

use cantrip_api::*;
use cantrip_mechanics::{effects, not_your_turn, targets};
use cantrip_oracle as oracle;

fn green_card(q: &dyn Query, asker: &Asker, id: ObjectId) -> bool {
    q.chars(id).colors.has(q.words(asker.source).color(Color::Green))
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::ARTIFACT_OR_ENCHANTMENT.between(0, 2)], effects::destroy_each_target),
    ways: &[way(exile_from_hand(1, green_card), ZoneKind::Hand, "Exile a green card from your hand")
        .condition(not_your_turn)],
    ..oracle::FORCE_OF_VIGOR
};

use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

fn blue_card(q: &dyn Query, asker: &Asker, id: ObjectId) -> bool {
    q.chars(id).colors.has(q.words(asker.source).color(Color::Blue))
}

/// "You may exile a blue card from your hand rather than pay this spell's mana cost." (CR 118.9): the alternative cost replaces the
/// {1}{U} in full, as Force of Negation's pitch does.
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], effects::return_first_target_to_hand),
    ways: &[way(exile_from_hand(1, blue_card), ZoneKind::Hand, "Exile a blue card from your hand")],
    ..oracle::SNAPBACK
};

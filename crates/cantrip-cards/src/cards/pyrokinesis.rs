use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

fn red_card(q: &dyn Query, asker: &Asker, id: ObjectId) -> bool {
    q.chars(id).colors.has(q.words(asker.source).color(Color::Red))
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE.between(0, TargetSpec::COUNTED)], effects::damage_divided_among_targets),
    divide: Some(Divide { total: 4, reads: None }),
    // You may exile a red card from your hand rather than pay this spell's mana cost (CR 118.9).
    ways: &[way(exile_from_hand(1, red_card), ZoneKind::Hand, "Exile a red card from your hand")],
    ..oracle::PYROKINESIS
};

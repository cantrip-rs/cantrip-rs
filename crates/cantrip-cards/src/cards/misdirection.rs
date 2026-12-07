use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

fn blue_card(q: &dyn Query, asker: &Asker, id: ObjectId) -> bool {
    q.chars(id).colors.has(q.words(asker.source).color(Color::Blue))
}

pub static CARD: CardDef = CardDef {
    // "Change the target of target spell with a single target" (CR 115.7a), as Deflection does.
    spell: spell(&[targets::SPELL_WITH_A_SINGLE_TARGET], effects::change_first_target),
    // "You may exile a blue card from your hand rather than pay this spell's mana cost" (CR 118.9).
    ways: &[way(exile_from_hand(1, blue_card), ZoneKind::Hand, "Exile a blue card from your hand")],
    ..oracle::MISDIRECTION
};

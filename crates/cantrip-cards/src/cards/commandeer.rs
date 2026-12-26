use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Blue cards": the color word read through this spell's words (CR 612).
fn blue_card(q: &dyn Query, asker: &Asker, id: ObjectId) -> bool {
    q.chars(id).colors.has(q.words(asker.source).color(Color::Blue))
}

pub static CARD: CardDef = CardDef {
    // "Gain control of target noncreature spell. You may choose new targets for it." (CR 112.2, 115.7d).
    spell: spell(&[targets::NONCREATURE_SPELL], effects::gain_control_of_target_spell_and_choose_new_targets),
    // "You may exile two blue cards from your hand rather than pay this spell's mana cost" (CR 118.9).
    ways: &[way(exile_from_hand(2, blue_card), ZoneKind::Hand, "Exile two blue cards from your hand")],
    ..oracle::COMMANDEER
};

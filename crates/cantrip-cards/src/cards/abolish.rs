use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Plains card" for the alternative cost (CR 118.9): a card in hand with that land type, a word of the card's text (CR 612.2).
fn plains_card(q: &dyn Query, asker: &Asker, id: ObjectId) -> bool {
    q.chars(id).has_subtype(q.words(asker.source).subtype(Subtype::Plains))
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::ARTIFACT_OR_ENCHANTMENT], effects::destroy_first_target),
    // "You may discard a Plains card rather than pay this spell's mana cost" (CR 118.9).
    ways: &[way(discard(1, plains_card), ZoneKind::Hand, "You may discard a Plains card rather than pay this spell's mana cost.")],
    ..oracle::ABOLISH
};

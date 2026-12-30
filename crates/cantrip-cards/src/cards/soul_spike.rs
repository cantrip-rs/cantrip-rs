use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Black cards": the color word read through this spell's words (CR 612).
fn black_card(q: &dyn Query, asker: &Asker, id: ObjectId) -> bool {
    q.chars(id).colors.has(q.words(asker.source).color(Color::Black))
}

pub static CARD: CardDef = CardDef {
    // "Soul Spike deals 4 damage to any target and you gain 4 life." (CR 120.3, 119.3): the damage and the life are one effect.
    spell: spell(&[targets::ANY], |g, item| effects::damage_target_and_gain_life(g, item, 4, 4)),
    // "You may exile two black cards from your hand rather than pay this spell's mana cost" (CR 118.9).
    ways: &[way(exile_from_hand(2, black_card), ZoneKind::Hand, "Exile two black cards from your hand")],
    ..oracle::SOUL_SPIKE
};

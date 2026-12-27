use cantrip_api::*;
use cantrip_mechanics::triggers;
use cantrip_oracle as oracle;

/// "An Eldrazi Spawn" (CR 109.2, 205.3m): a permanent with both creature types, token or not, the words read through the spell's
/// text (CR 612.2).
fn eldrazi_spawn(q: &dyn Query, asker: &Asker, id: ObjectId) -> bool {
    let words = q.words(asker.source);
    q.chars(id).has_subtype(words.subtype(Subtype::Eldrazi)) && q.chars(id).has_subtype(words.subtype(Subtype::Spawn))
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggers::annihilator::<1>(
        "Annihilator 1 (Whenever this creature attacks, defending player sacrifices a permanent of their choice.)",
    )],
    // You may sacrifice four Eldrazi Spawn rather than pay this spell's mana cost (CR 118.9).
    ways: &[way(Cost::sacrifice(4, eldrazi_spawn), ZoneKind::Hand, "Sacrifice four Eldrazi Spawn")],
    ..oracle::HAND_OF_EMRAKUL
};

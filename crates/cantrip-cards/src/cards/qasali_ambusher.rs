use cantrip_api::*;
use cantrip_oracle as oracle;

/// "If a creature is attacking you and you control a Forest and a Plains" (CR 118.9, 205.3i, 508.1b): a creature attacking you,
/// not a planeswalker or battle of yours (the ruling), at any time of the combat; land types, not names, one land with both
/// being enough (the ruling), each read through the spell's words (CR 612).
fn attacked_with_a_forest_and_a_plains(q: &dyn Query, asker: &Asker) -> bool {
    let words = q.words(asker.source);
    let has = |subtype: Subtype| q.permanents_of(asker.controller).into_iter().any(|id| q.chars(id).has_subtype(subtype));
    q.state().attackers.iter().any(|a| a.target == Target::Player(asker.controller))
        && has(words.subtype(Subtype::Forest))
        && has(words.subtype(Subtype::Plains))
}

/// Reach is a core keyword. "You may cast this creature without paying its mana cost and as though it had flash" (CR 307.5, 702.8):
/// both belong to this one way of casting it.
pub static CARD: CardDef = CardDef {
    ways: &[way(Cost::NONE, ZoneKind::Hand, "Without paying its mana cost")
        .condition(attacked_with_a_forest_and_a_plains)
        .instant_speed()],
    ..oracle::QASALI_AMBUSHER
};

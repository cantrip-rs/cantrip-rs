use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "If an opponent controls a Forest and you control an Island" (CR 118.9, 205.3i): land types, not names, each read through
/// the spell's words (CR 612), as the casting begins.
fn an_opponent_has_a_forest_and_you_an_island(q: &dyn Query, asker: &Asker) -> bool {
    let words = q.words(asker.source);
    let has = |p: PlayerId, subtype: Subtype| q.permanents_of(p).into_iter().any(|id| q.chars(id).has_subtype(subtype));
    has(asker.controller, words.subtype(Subtype::Island))
        && q.state().opponents(asker.controller).any(|p| has(p, words.subtype(Subtype::Forest)))
}

/// "Put target creature on top of its owner's library."
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], effects::put_first_target_on_top_of_library),
    ways: &[way(Cost::NONE, ZoneKind::Hand, "Without paying its mana cost").condition(an_opponent_has_a_forest_and_you_an_island)],
    ..oracle::SUBMERGE
};

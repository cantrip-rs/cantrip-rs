use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Target creature that isn't an Angel, a Demon, a Devil, or a Dragon" (CR 115.1, 205.3m): judged as it is chosen and again as the
/// spell resolves (CR 608.2b). The creature types are read through this card's own text (CR 612.2).
fn creature_not_an_angel_demon_devil_or_dragon(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    let words = q.words(asker.source);
    targets::creature_filter(q, asker, t)
        && matches!(t, Target::Object(id) if !q.chars(id).has_subtype(words.subtype(Subtype::Angel))
            && !q.chars(id).has_subtype(words.subtype(Subtype::Demon))
            && !q.chars(id).has_subtype(words.subtype(Subtype::Devil))
            && !q.chars(id).has_subtype(words.subtype(Subtype::Dragon)))
}

/// "Destroy target non-Angel, non-Demon, non-Devil, non-Dragon creature." (CR 701.8a, 608.2b)
pub static CARD: CardDef = CardDef {
    spell: spell(&[target(creature_not_an_angel_demon_devil_or_dragon)], effects::destroy_first_target),
    ..oracle::POWER_WORD_KILL
};

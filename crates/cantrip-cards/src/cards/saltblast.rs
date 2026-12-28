use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Target nonwhite permanent" (CR 115.1, 105.2): a permanent on the battlefield that is not white; a colorless one qualifies.
fn nonwhite_permanent(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    matches!(t, Target::Object(id) if targets::permanent(q, id) && !q.chars(id).colors.has(q.words(asker.source).color(Color::White)))
}

/// "Destroy target nonwhite permanent." (CR 701.8a, 105.2, 608.2b)
pub static CARD: CardDef = CardDef {
    spell: spell(&[target(nonwhite_permanent)], effects::destroy_first_target),
    ..oracle::SALTBLAST
};

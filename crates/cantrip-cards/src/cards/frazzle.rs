use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// A spell on the stack that is not blue (CR 105.2, 115.1a): a colorless spell is one, a blue one is not.
fn nonblue_spell(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    (targets::SPELL.filter)(q, asker, t) && matches!(t, Target::Object(id) if !q.chars(id).colors.has(q.words(asker.source).color(Color::Blue)))
}

/// "Counter target nonblue spell." (CR 701.6, 608.2b).
pub static CARD: CardDef = CardDef {
    spell: spell(&[target(nonblue_spell)], effects::counter_first_target),
    ..oracle::FRAZZLE
};

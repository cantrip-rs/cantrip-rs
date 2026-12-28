use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Multicolored spell" (CR 105.2b, 115.1a): a spell on the stack of two or more colors.
fn multicolored_spell(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    (targets::SPELL.filter)(q, asker, t) && matches!(t, Target::Object(id) if q.chars(id).colors.0.count_ones() >= 2)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[target(multicolored_spell)], effects::counter_first_target),
    ..oracle::NEUTRALIZING_BLAST
};
